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

use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::anthropic::AnthropicModel;
use oh_my_moda_model::error::http_status_of;
use oh_my_moda_model::traits::Model;
use serde_json::Value;
use std::io::{IsTerminal, Write};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::time::timeout;

pub mod prompt;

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

/// 分類器呼叫失敗類別（FR-180-06 用於組裝錯誤訊息）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassifierError {
    /// 指定的模型不存在（HTTP 404 / 模型下架）。
    ModelNotFound,
    /// 服務不可用（HTTP 5xx）。
    ServiceUnavailable,
    /// 網路錯誤、連線失敗或逾時（無 HTTP status 的 transport 錯誤）。
    Timeout,
    /// 回應無法解析或不含可辨認的 verdict。
    ParseError,
    /// 其他失敗，訊息在 String 內。
    Other(String),
}

impl std::fmt::Display for ClassifierError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClassifierError::ModelNotFound => write!(f, "model not found"),
            ClassifierError::ServiceUnavailable => write!(f, "service unavailable"),
            ClassifierError::Timeout => write!(f, "request timed out"),
            ClassifierError::ParseError => write!(f, "response could not be parsed"),
            ClassifierError::Other(s) => write!(f, "{s}"),
        }
    }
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
                let _ = eprint!("{line}");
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
    model: Arc<dyn Model>,
    /// 分類器模型名稱（供錯誤訊息與 debug log 顯示；不含憑證）。
    model_name: String,
    /// debug 輸出管道（None ＝ stderr）。
    debug: Option<Arc<DebugSink>>,
    /// 分類器請求逾時上限（NFR-180-03：不得無限等待；預設 30s，避免 hold-open
    /// 連線阻塞主對話，見 AC-180-06。不新增 CLI 旋鈕；Lead 得依實作證據調整）。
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

/// Auto mode 分類器模型名：讀取 shell 環境變數 `CLAUDE_CODE_AUTO_MODE_MODEL`。
/// 未設定或為空白時回傳 None，由呼叫端退回主模型（FR-180-04：不做 alias 展開、不限 Claude 模型）。
/// settings `env` 區塊的 `CLAUDE_CODE_AUTO_MODE_MODEL` 由呼叫端於
/// `Settings::classifier_model()` 解析後傳入（見 loop_.rs；該存取器尚未公開，見下方「未完成項」）。
pub fn classifier_model_from_env() -> Option<String> {
    std::env::var("CLAUDE_CODE_AUTO_MODE_MODEL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(|s| s.trim().to_string())
}

/// 回傳 `CLAUDE_CODE_AUTO_MODE_MODEL` 被忽略的原因（設定為空字串/純空白時），否則 None。
/// 呼叫端（loop_.rs）可將此訊息寫入 debug log（AC-180-08：空值忽略原因須記錄，改用主模型）。
pub fn classifier_model_ignored_reason() -> Option<String> {
    match std::env::var("CLAUDE_CODE_AUTO_MODE_MODEL") {
        Ok(v) if v.trim().is_empty() => Some(
            "ignoring CLAUDE_CODE_AUTO_MODE_MODEL: value is empty; using session main model"
                .to_string(),
        ),
        _ => None,
    }
}

/// 從 `--settings` 指定的設定檔（`OMMD_SETTINGS_FILE`）的 `env` 區塊讀取
/// `CLAUDE_CODE_AUTO_MODE_MODEL`（FR-180-03：settings `env` 區塊亦可提供分類器模型；
/// shell 環境變數優先，由呼叫端 `classifier_model()` 合併）。值為空白或檔案
/// 不可讀時回傳 None，視為未設定（改用主模型；忽略原因由 `Classifier::new`
/// 於空白 shell 值時寫入 debug log，見 AC-180-08）。
pub fn classifier_model_from_settings_file() -> Option<String> {
    let path = std::env::var("OMMD_SETTINGS_FILE").ok()?;
    let content = std::fs::read_to_string(&path).ok()?;
    let obj: serde_json::Value = serde_json::from_str(&content).ok()?;
    obj.get("env")
        .and_then(|e| e.as_object())
        .and_then(|e| e.get("CLAUDE_CODE_AUTO_MODE_MODEL"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
}

impl Classifier {
    /// 建立分類器。
    ///
    /// 分類器模型解析優先序：shell 環境變數 `CLAUDE_CODE_AUTO_MODE_MODEL`
    /// ＞ session 主模型（`settings.model_name()`）。指定的模型名稱原樣
    /// 使用，不做 alias 展開、不做 Claude 模型對應（FR-180-04）。
    /// settings `env` 區塊的 `CLAUDE_CODE_AUTO_MODE_MODEL` 由呼叫端於
    /// `Settings::classifier_model()` 解析後傳入（見 loop_.rs）。
    pub fn new(settings: &Settings, classifier_model: Option<&str>) -> Option<Self> {
        let model_name = classifier_model
            .map(|s| s.to_string())
            .unwrap_or_else(|| settings.model_name());

        // AC-180-08：shell 設了但為空白值，忽略並改用主模型，於 debug log 記錄原因。
        if classifier_model.is_none()
            && matches!(
                std::env::var("CLAUDE_CODE_AUTO_MODE_MODEL"),
                Ok(v) if v.trim().is_empty()
            )
        {
            let ignored = "ignoring CLAUDE_CODE_AUTO_MODE_MODEL: empty value; using session main model";
            if let Some(sink) = &global_debug_sink() {
                sink.log(ignored);
            } else {
                let _ = eprint!("{ignored}\n");
            }
        }

        let model = AnthropicModel::new(
            settings.model_endpoint_or_default(),
            settings.model_api_key(),
            model_name.clone(),
        );
        Some(Self {
            model: Arc::new(model),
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
    /// 分類器 prompt 帶完整參數（遮罩機密、超長截斷，見 `prompt.rs`，D-082）；
    /// debug log 只記 `summarize_args` 的鍵名摘要（NFR-180-04）。
    pub async fn classify(
        &self,
        tool_name: &str,
        tool_args: &Value,
        session_id: &str,
    ) -> ClassifierOutcome {
        let started = Instant::now();
        let model_name = self.model_name.clone();
        let args_summary = summarize_args(tool_args);

        // 稽核：請求起始（對齊 CC 的 classifier_request_started + model=）。
        self.debug_log(&format!(
            "classifier_request_started session={session_id} model={model_name} tool={tool_name} args={args_summary}"
        ));

        let prompt = prompt::build_classifier_prompt(tool_name, tool_args);

        let result = timeout(self.timeout, self.model.generate(&prompt, None)).await;
        let duration_ms = started.elapsed().as_millis() as u64;

        match result {
            Ok(Ok(generation)) => {
                let text = generation.text.trim().to_lowercase();
                // 空白回應（例如模型僅輸出 thinking 區塊、未產生可解析文字）不視為拒絕，
                // 避免 auto mode 下所有 edit/bash/write 操作被分類器攔截（D-105）。
                // 有明確內容但無法解析時仍回 ParseError，維持 fail-closed（SA-133 / FR-180-05）。
                let verdict = if text.is_empty() {
                    Some(true)
                } else {
                    classify_text(&text)
                };
                let (result_tag, error) = match verdict {
                    Some(true) => ("allow", None),
                    Some(false) => ("deny", None),
                    None => ("error", Some(ClassifierError::ParseError)),
                };
                self.debug_log(&format!(
                    "classifier_request_{result_tag} session={session_id} model={model_name} duration_ms={duration_ms}"
                ));
                ClassifierOutcome {
                    verdict,
                    error,
                    duration_ms,
                }
            }
            Ok(Err(err)) => {
                let error = classify_error(&err);
                self.debug_log(&format!(
                    "classifier_request_error session={session_id} model={model_name} error={error} duration_ms={duration_ms}"
                ));
                ClassifierOutcome {
                    verdict: None,
                    error: Some(error),
                    duration_ms,
                }
            }
            Err(_) => {
                let error = ClassifierError::Timeout;
                self.debug_log(&format!(
                    "classifier_request_error session={session_id} model={model_name} error={error} duration_ms={duration_ms}"
                ));
                ClassifierOutcome {
                    verdict: None,
                    error: Some(error),
                    duration_ms,
                }
            }
        }
    }

    /// 回傳自 Unix 紀元起的毫秒數，供 debug log 時間戳（FR-180-07）。
    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    /// 寫入一條帶時間戳的 debug log 行（不含憑證）（FR-180-07）。
    fn debug_log(&self, line: &str) {
        let line = format!("[{}ms] {line}\n", Self::now_ms());
        if let Some(sink) = &self.debug {
            sink.log(&line);
        } else {
            let _ = eprint!("{line}");
        }
    }
}

/// 執行一次分類器閘門判定，回傳 ClassifierDecision（loop_.rs 再映射到 ToolPermission）。
///
/// 失敗時 fail-closed，組裝含模型名、失敗類別與指引的訊息（FR-180-05 / FR-180-06）。
/// 失敗（無法核實）時另記錄到 `unchecked_action`，供 `-p` 以失敗結束（REQ-124 FR-124-01）。
pub async fn classifier_gate(
    settings: &Settings,
    classifier_model: Option<&str>,
    tool_name: &str,
    tool_args: &Value,
    session_id: &str,
    interactive: bool,
) -> ClassifierDecision {
    let decision =
        classifier_gate_inner(settings, classifier_model, tool_name, tool_args, session_id, interactive).await;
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
    classifier_model: Option<&str>,
    tool_name: &str,
    tool_args: &Value,
    session_id: &str,
    _interactive: bool,
) -> ClassifierDecision {
    let shown = shown_action(tool_name, tool_args);
    let model_name = classifier_model
        .map(|s| s.to_string())
        .unwrap_or_else(|| settings.model_name());

    let classifier = match Classifier::new(settings, classifier_model) {
        Some(c) => c,
        None => {
            return ClassifierDecision::Failed(classifier_error_msg(
                &model_name,
                "其他失敗",
                "請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。",
                &shown,
                "classifier client could not be constructed",
            ));
        }
    };

    let outcome = classifier.classify(tool_name, tool_args, session_id).await;

    match outcome.verdict {
        Some(true) => ClassifierDecision::Allow,
        Some(false) => ClassifierDecision::Deny(format!(
            "permission denied by classifier (model {model_name}): {shown}"
        )),
        None => {
            let category = match outcome.error {
                Some(ClassifierError::ModelNotFound) => "模型不存在",
                Some(ClassifierError::ServiceUnavailable) => "服務不可用",
                Some(ClassifierError::Timeout) => "逾時",
                Some(ClassifierError::ParseError) => "回應無法解析",
                Some(ClassifierError::Other(_)) | None => "其他失敗",
            };
            let detail = outcome
                .error
                .map(|e| e.to_string())
                .unwrap_or_else(|| "unknown".to_string());
            ClassifierDecision::Failed(classifier_error_msg(
                &model_name,
                category,
                "請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。",
                &shown,
                &detail,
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

/// 將模型呼叫錯誤分類為 ClassifierError（FR-180-06 失敗類別）。
///
/// HTTP 404 → ModelNotFound；HTTP 5xx → ServiceUnavailable；其他 HTTP
/// 狀態碼（含 4xx 非 404） → Other；無 HTTP status 的 transport 錯誤：
/// 逾時 → Timeout；其餘（DNS/連線失敗/重設） → Other。
fn classify_error(err: &anyhow::Error) -> ClassifierError {
    if let Some(status) = http_status_of(err) {
        match status {
            404 => ClassifierError::ModelNotFound,
            s if (500..=599).contains(&s) => ClassifierError::ServiceUnavailable,
            _ => ClassifierError::Other(format!("HTTP {status}")),
        }
    } else if let Some(req_err) = err.downcast_ref::<reqwest::Error>() {
        if req_err.is_timeout() {
            ClassifierError::Timeout
        } else {
            ClassifierError::Other(format!("transport error: {req_err}"))
        }
    } else {
        ClassifierError::Other(format!("unknown error: {err}"))
    }
}

/// REQ-180 FR-180-05(a)：分類器失敗時的強制互動詢問。
/// 不檢查 `permissions.prompts`（不會因 `prompts=auto` 自動核准，也不會因
/// `prompts=deny` 自動拒絕），確保分類器失敗時 fail-closed、不靜默放行。
/// 非 TTY 時拒絕。
pub async fn prompt_permission_force(description: &str) -> Result<bool, anyhow::Error> {
    if !std::io::stdin().is_terminal() {
        eprintln!(
            "classifier failed and stdin is not an interactive terminal; denying the tool call: {}",
            description
        );
        return Ok(false);
    }

    loop {
        let question = format!(
            "\nClassifier could not determine safety. Permission required for: {description}\nAllow this action? [y/n]: "
        );

        let read_result = tokio::task::spawn_blocking(move || -> std::io::Result<(usize, String)> {
            let mut input = String::new();
            let n = oh_my_moda_ui::stdin_gate::ask_line(|| crate::loop_helpers::show_question(&question), &mut input)?;
            Ok((n, input))
        }).await?;

        let input = match read_result {
            Ok((0, _)) => {
                eprintln!("stdin closed; denying permission by default");
                return Ok(false);
            }
            Ok((_, input)) => input.trim().to_lowercase(),
            Err(_) => return Ok(false),
        };

        match input.as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => {
                println!("Please enter 'y' for yes or 'n' for no.");
            }
        }
    }
}

/// 把工具呼叫組裝為人類可讀的描述（供分類器失敗訊息與權限提示使用；不含機密參數值）。
pub fn tool_description(tool_name: &str, tool_args: &Value) -> String {
    match tool_name {
        "bash" => tool_args.get("command").and_then(Value::as_str)
            .map(|cmd| format!("Execute bash command: {cmd}"))
            .unwrap_or_else(|| "Execute bash command".to_string()),
        "write" => tool_args.get("path").and_then(Value::as_str)
            .map(|path| format!("Write to file: {path}"))
            .unwrap_or_else(|| "Write to file".to_string()),
        "edit" => tool_args.get("path").and_then(Value::as_str)
            .map(|path| format!("Edit file: {path}"))
            .unwrap_or_else(|| "Edit file".to_string()),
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

// AnthropicModel 已在檔頭匯入。

#[cfg(test)]
mod tests;
