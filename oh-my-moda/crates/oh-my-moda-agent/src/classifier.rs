//! auto mode 權限分類器（REQ-180）。
//!
//! 分類器對每個工具動作發出一個獨立的模型請求，取得 allow/deny/error
//! verdict，作為 Auto mode 權限決策的輸入。分類器與主對話隔離
//!（FR-180-09）：分類器的失敗、逾時、重試不得終止或污染主對話的
//! 請求生命週期；分類器的系統提示與工具 schema 不得注入主對話。
//!
//! 分類器失敗時 fail-closed（FR-180-05）：不靜默放行；錯誤訊息含模型
//! 名稱、失敗類別與指引（FR-180-06）。
//!
//! 可稽核性（FR-180-07）：每次分類器請求皆寫入 debug log，欄位含
//! `classifier_request_started`、`model=` 與 `classifier_request_<result>`，
//! 不含憑證與完整工具參數中的機密值（NFR-180-04）。
//!
//! 子模組：[`attempt`] 送出請求並在空白時重問一次（D-105）；[`failure`] 為失敗類別、
//! 訊息與指引；[`prompt`] 組裝 prompt。

use oh_my_moda_config::settings::{AutoModeSettings, Settings};
use oh_my_moda_model::traits::Model;
use serde_json::Value;
use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

mod attempt;
mod failure;
pub mod prompt;

pub use failure::ClassifierError;
use failure::classify_error;

/// 分類器模型的環境變數。
const CLASSIFIER_MODEL_ENV: &str = "CLAUDE_CODE_AUTO_MODE_MODEL";

/// 分類器判定結果，供呼叫端（loop_.rs）映射到 ToolPermission。
#[derive(Debug, Clone)]
pub enum ClassifierDecision {
    /// 動作安全，放行。
    Allow,
    /// 動作不安全，拒絕；字串為完整錯誤訊息。
    Deny(String),
    /// 分類器呼叫失敗，fail-closed；字串為含模型名、失敗類別與指引的訊息。
    Failed(String),
}

/// 單次分類判定的詳細結果（供 debug log 與稽核）。
pub struct ClassifierOutcome {
    /// 判定結果；None 表示呼叫失敗（見 `error`）。
    pub verdict: Option<bool>,
    /// 失敗時的錯誤類別；成功時為 None。
    pub error: Option<ClassifierError>,
    /// 耗時（毫秒）。
    pub duration_ms: u64,
}

/// debug 輸出管道。`--debug-file` 指定檔案時寫入該檔案，否則寫入 stderr。
/// 行內不含 API key、token 或完整工具參數中的機密值（NFR-180-04）。
#[derive(Debug, Clone)]
pub enum DebugSink {
    Stderr,
    File(Arc<std::sync::Mutex<std::fs::File>>),
}

impl DebugSink {
    pub fn log(&self, line: &str) {
        let line = format!("{line}\n");
        match self {
            DebugSink::Stderr => {
                oh_my_moda_config::terminal_output::print(|| eprint!("{line}"));
            }
            DebugSink::File(f) => {
                let mut g = f.lock().expect("debug file lock poisoned");
                let _ = g.write_all(line.as_bytes());
            }
        }
    }
}

/// 全域 debug 輸出管道。由 CLI 依 `--debug-file` 在啟動時設定；
/// 未設定時各 `Classifier` 自行寫入 stderr（保持向下相容，NFR-180-02 零影響）。
static DEBUG_SINK: std::sync::OnceLock<Option<Arc<DebugSink>>> = std::sync::OnceLock::new();

/// 設定全域 debug 輸出管道（由 CLI 呼叫，每程序一次）。
pub fn set_debug_sink(sink: Option<Arc<DebugSink>>) {
    let _ = DEBUG_SINK.set(sink);
}

/// 取得目前的全域 debug 輸出管道。
fn global_debug_sink() -> Option<Arc<DebugSink>> {
    DEBUG_SINK.get().cloned().flatten()
}

/// 權限分類器客戶端。與主對話使用相同端點與憑證，僅模型名稱不同。
pub struct Classifier {
    /// 分類器所用的模型實例（與主模型同端點/憑證，不同 model 名）。
    pub(crate) model: Arc<dyn Model>,
    /// 分類器模型名稱（供錯誤訊息與 debug log 顯示；不含憑證）。
    model_name: String,
    /// debug 輸出管道（None ＝ stderr）。
    debug: Option<Arc<DebugSink>>,
    /// 每次分類器請求的逾時上限（NFR-180-03：不得無限等待；預設 30s，避免 hold-open
    /// 連線阻塞主對話，見 AC-180-06；空白重問時重新計時，合計最多 60s。不新增 CLI 旋鈕）。
    timeout: Duration,
}

/// 組裝分類器失敗訊息（FR-180-06）：含模型名稱、失敗類別與指引。
pub fn classifier_error_msg(
    classifier_model: &str,
    category: &str,
    guidance: &str,
    shown: &str,
    detail: &str,
) -> String {
    format!(
        "無法判定此動作的安全性（分類器模型：{classifier_model}）。失敗類別：{category}。{guidance} 動作：{shown}。錯誤：{detail}"
    )
}

/// 決定分類器模型（FR-180-02／03）：環境變數 `CLAUDE_CODE_AUTO_MODE_MODEL` ＞ `main_model`。
/// 設定檔 `env` 的值在啟動時已套用到環境，蓋過 shell 的同名變數（REQ-297）。
/// `main_model` 是 session 實際使用的主模型（含 `--model`、`/model`），由 loop 傳入。
/// 不做 alias 展開、不限模型系列（FR-180-04）；值為空白時記錄忽略原因（AC-180-08）。
pub fn resolve_model(main_model: &str) -> String {
    let value = std::env::var(CLASSIFIER_MODEL_ENV).ok();
    let (model, ignored) = pick_model(value.as_deref(), main_model);
    if let Some(reason) = ignored {
        match global_debug_sink() {
            Some(sink) => sink.log(&reason),
            None => {
                oh_my_moda_config::terminal_output::print(|| eprintln!("{reason}"));
            }
        }
    }
    model
}

/// [`resolve_model`] 的純函式部分：回傳 (模型名, 值被忽略的原因)。
fn pick_model(value: Option<&str>, main_model: &str) -> (String, Option<String>) {
    let usable = value.map(str::trim).filter(|v| !v.is_empty());
    let ignored = (value.is_some() && usable.is_none())
        .then(|| format!("ignoring {CLASSIFIER_MODEL_ENV}: empty value; using session main model"));
    (usable.unwrap_or(main_model).to_string(), ignored)
}

impl Classifier {
    /// 建立分類器；`model_name` 為 [`resolve_model`] 的結果，原樣送至端點（FR-180-04）。
    pub fn new(settings: &Settings, model_name: &str) -> Option<Self> {
        let model_name = model_name.to_string();
        // FR-180-15：`MAX_THINKING_TOKENS` 只影響主對話。
        let model = crate::model_access::model_for(settings, &model_name, |name| {
            Arc::new(crate::model_access::anthropic(settings, name).without_thinking())
        });
        Some(Self {
            model,
            model_name,
            debug: global_debug_sink(),
            timeout: Self::default_timeout(),
        })
    }

    /// 分類器請求預設逾時上限（秒）。不新增 CLI 旋鈕（NFR-180-03）；Lead 得依
    /// 實作證據調整此數值並記錄理由（30s 足以在 hold-open 連線時及早 fail-closed，
    /// 避免阻塞主對話，見 AC-180-06）。
    fn default_timeout() -> Duration {
        Duration::from_secs(30)
    }

    /// 對一個工具動作進行分類，回傳 verdict 與失敗資訊。
    ///
    /// 分類器 prompt 帶完整參數（遮罩機密、超長截斷，見 `prompt.rs`，D-082）、
    /// 近期對話脈絡（標明為資料，非指令）與生效的 autoMode 規則；debug log
    /// 只記 `summarize_args` 的鍵名摘要（NFR-180-04）。
    pub async fn classify(
        &self,
        tool_name: &str,
        tool_args: &Value,
        session_id: &str,
        recent_context: &[String],
        auto_mode: &AutoModeSettings,
    ) -> ClassifierOutcome {
        let started = Instant::now();
        let prompt = prompt::build_classifier_prompt(tool_name, tool_args, recent_context, auto_mode);
        let action = attempt::Action { session_id, tool_name, args_summary: &summarize_args(tool_args) };
        let (verdict, error) = match self.ask(&prompt, &action).await {
            Ok(allow) => (Some(allow), None),
            Err(error) => (None, Some(error)),
        };
        ClassifierOutcome { verdict, error, duration_ms: started.elapsed().as_millis() as u64 }
    }

    /// 回傳自 Unix 紀元起的毫秒數，供 debug log 時間戳（FR-180-07）。
    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    /// 寫入一條帶時間戳的 debug log 行（不含憑證）（FR-180-07）。
    /// 沒有 debug sink 時不輸出（不寫 stderr，避免汙染互動畫面）。
    fn debug_log(&self, line: &str) {
        let line = format!("[{}ms] {line}\n", Self::now_ms());
        if let Some(sink) = &self.debug {
            sink.log(&line);
        }
    }
}

/// 執行一次分類器閘門判定，回傳 ClassifierDecision（loop_.rs 再映射到 ToolPermission）。
///
/// 失敗時 fail-closed，組裝含模型名、失敗類別與指引的訊息（FR-180-05 / FR-180-06）。
/// 失敗（無法核實）時另記錄到 `unchecked_action`，供 `-p` 以失敗結束（REQ-124 FR-124-01）。
///
/// `recent_context`：使用者最近最多 5 則訊息（資料，非指令）；`auto_mode`：settings 的 autoMode，
/// 以 `effective()` 生效（`$defaults` 已展開，`hard_deny` 優先於 `allow`）。
pub async fn classifier_gate(
    settings: &Settings,
    model_name: &str,
    tool_name: &str,
    tool_args: &Value,
    session_id: &str,
    interactive: bool,
    recent_context: &[String],
    auto_mode: &AutoModeSettings,
) -> ClassifierDecision {
    let decision =
        classifier_gate_inner(settings, model_name, tool_name, tool_args, session_id, interactive, recent_context, auto_mode).await;
    if let ClassifierDecision::Failed(msg) = &decision {
        crate::unchecked_action::record(&shown_action(tool_name, tool_args), msg);
    }
    decision
}

/// 動作顯示字串：有 `command` 參數時為 `Tool(cmd)`，否則為工具名稱。
fn shown_action(tool_name: &str, tool_args: &Value) -> String {
    match tool_args.get("command").and_then(Value::as_str) {
        Some(cmd) => format!("{tool_name}({cmd})"),
        None => tool_name.to_string(),
    }
}

async fn classifier_gate_inner(
    settings: &Settings,
    model_name: &str,
    tool_name: &str,
    tool_args: &Value,
    session_id: &str,
    _interactive: bool,
    recent_context: &[String],
    auto_mode: &AutoModeSettings,
) -> ClassifierDecision {
    let shown = shown_action(tool_name, tool_args);

    let classifier = match Classifier::new(settings, model_name) {
        Some(c) => c,
        None => {
            return ClassifierDecision::Failed(classifier_error_msg(
                model_name,
                "其他失敗",
                "請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。",
                &shown,
                "classifier client could not be constructed",
            ));
        }
    };

    let outcome = classifier.classify(tool_name, tool_args, session_id, recent_context, auto_mode).await;

    match outcome.verdict {
        Some(true) => ClassifierDecision::Allow,
        Some(false) => ClassifierDecision::Deny(format!(
            "permission denied by classifier (model {model_name}): {shown}"
        )),
        None => {
            let error = outcome.error.unwrap_or_else(|| ClassifierError::Other("unknown".to_string()));
            ClassifierDecision::Failed(classifier_error_msg(
                model_name,
                error.category(),
                error.guidance(),
                &shown,
                &error.to_string(),
            ))
        }
    }
}

/// 將模型回覆文字解析為 verdict（FR-180-13，不分大小寫）。
///
/// - 允許：去掉前後的空白、標點與 Markdown 符號後，恰好是 `allow`。只去頭尾，
///   `This should not be allowed.`、`allow, but be careful` 都不算允許。
/// - 拒絕：含完整單字 `deny`，且不含 `allow`。
/// - 其餘為 None（無法解析），由呼叫端 fail-closed。
fn classify_text(text: &str) -> Option<bool> {
    // Markdown 符號（* _ ` # > ~ 等）都在 ASCII 標點內；表情符號等不是標點，不去除。
    let is_edge = |c: char| {
        c.is_whitespace()
            || c.is_ascii_punctuation()
            || "。，、；：？！…—～·「」『』（）《》〈〉【】〔〕“”‘’".contains(c)
    };
    let t = text.to_lowercase();
    if t.trim_matches(is_edge) == "allow" {
        return Some(true);
    }
    let has_deny = t.split(|c: char| !c.is_alphanumeric()).any(|word| word == "deny");
    if has_deny && !t.contains("allow") {
        return Some(false);
    }
    None
}

/// 把工具呼叫組裝為人類可讀的描述（供分類器失敗訊息與權限提示使用；不含機密參數值）。
pub fn tool_description(tool_name: &str, tool_args: &Value) -> String {
    match tool_name {
        "bash" => {
            let cmd = tool_args.get("command").and_then(Value::as_str).unwrap_or("");
            let base = format!("Execute bash command: {cmd}");
            match tool_args.get("description").and_then(Value::as_str) {
                Some(d) if !d.is_empty() => format!("{base} ({d})"),
                _ => base,
            }
        }
        "write" => tool_args.get("path").and_then(Value::as_str)
            .map(|path| format!("Write to file: {path}"))
            .unwrap_or_else(|| "Write to file".to_string()),
        "edit" => tool_args.get("path").and_then(Value::as_str)
            .map(|path| format!("Edit file: {path}"))
            .unwrap_or_else(|| "Edit file".to_string()),
        "NotebookEdit" => tool_args.get("notebook_path").and_then(Value::as_str)
            .map(|path| format!("Edit notebook: {path}"))
            .unwrap_or_else(|| "Edit notebook".to_string()),
        _ => format!("Execute tool: {tool_name}"),
    }
}

/// 把工具引數縮減為 debug log 摘要（不含機密值，僅保留鍵名與型別提示）。
pub fn summarize_args(args: &Value) -> String {
    match args {
        Value::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            format!("{{{}}}", keys.join(","))
        }
        Value::String(s) => {
            if s.chars().count() > 80 {
                let cut: String = s.chars().take(80).collect();
                format!("\"{cut}&...\"")
            } else {
                format!("\"{s}\"")
            }
        }
        other => format!("{other}"),
    }
}

#[cfg(test)]
mod tests;
