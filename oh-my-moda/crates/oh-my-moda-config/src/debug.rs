//! REQ-016：偵錯模式（`-d, --debug [filter]`、`--debug-file <path>`），對標 Claude Code。
//!
//! - `--debug`：啟用偵錯輸出（全部類別）。
//! - `--debug=hooks,mcp`：只輸出列出的類別；`--debug='!hooks,!mcp'`：排除列出的類別。
//!   同時混用包含與排除為無效語法：印警告並改為輸出全部類別（NFR-016-03）。
//! - `--debug-file <path>`：偵錯行寫入該檔（附加），並隱式啟用偵錯模式（FR-016-05）。
//!
//! 每行格式：`<RFC3339 時間> [DEBUG] [<類別>] <訊息>`；未指定檔案時寫入 stderr。
//! 已知類別：`startup`、`hooks`、`mcp`（其他 crate 可自行使用新類別名）。
//! 偵錯行不得含 API key、token 等憑證。

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// 類別過濾器。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DebugFilter {
    /// 不過濾：輸出全部類別。
    #[default]
    All,
    /// 只輸出這些類別（小寫）。
    Include(Vec<String>),
    /// 輸出這些類別以外的全部類別（小寫）。
    Exclude(Vec<String>),
}

impl DebugFilter {
    /// 解析過濾器字串（逗號分隔；`!` 前綴表示排除）。
    /// 混用包含與排除時回傳 Err（警告文字），呼叫端改用 [`DebugFilter::All`]。
    pub fn parse(spec: &str) -> Result<Self, String> {
        let items: Vec<&str> = spec.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
        let negated = items.iter().filter(|s| s.starts_with('!')).count();
        let names = |strip: bool| -> Vec<String> {
            items
                .iter()
                .map(|s| if strip { s.trim_start_matches('!') } else { s }.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty())
                .collect()
        };
        if negated == 0 {
            let inc = names(false);
            return Ok(if inc.is_empty() { DebugFilter::All } else { DebugFilter::Include(inc) });
        }
        if negated == items.len() {
            let exc = names(true);
            return Ok(if exc.is_empty() { DebugFilter::All } else { DebugFilter::Exclude(exc) });
        }
        Err(format!(
            "warning: invalid --debug filter {spec:?}: cannot mix included and excluded (!) categories; showing all debug categories"
        ))
    }

    /// 該類別是否輸出（不分大小寫）。
    pub fn allows(&self, category: &str) -> bool {
        let cat = category.to_ascii_lowercase();
        match self {
            DebugFilter::All => true,
            DebugFilter::Include(list) => list.iter().any(|c| *c == cat),
            DebugFilter::Exclude(list) => !list.iter().any(|c| *c == cat),
        }
    }

    /// 人類可讀的過濾器描述（供 `/debug` 狀態顯示）。
    pub fn describe(&self) -> String {
        match self {
            DebugFilter::All => "all categories".to_string(),
            DebugFilter::Include(list) => format!("only {}", list.join(", ")),
            DebugFilter::Exclude(list) => format!("all except {}", list.join(", ")),
        }
    }
}

/// 啟用中的偵錯設定。
#[derive(Debug, Default)]
pub struct DebugConfig {
    pub filter: DebugFilter,
    /// `--debug-file` 路徑；None ＝ stderr。
    pub file: Option<PathBuf>,
}

impl DebugConfig {
    /// 狀態文字（FR-016-06）。`None` ＝ 偵錯模式未啟用。
    pub fn status_text(cfg: Option<&DebugConfig>) -> String {
        match cfg {
            None => "Debug mode: disabled\n  Enable with: ommd --debug [filter] or ommd --debug-file <path>\n".to_string(),
            Some(c) => format!(
                "Debug mode: enabled\n  Filter: {}\n  Output: {}\n",
                c.filter.describe(),
                c.file.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "stderr".to_string())
            ),
        }
    }
}

struct DebugState {
    config: DebugConfig,
    out: Option<Mutex<File>>,
}

static STATE: OnceLock<DebugState> = OnceLock::new();

/// 依 CLI 旗標啟用偵錯模式（每程序一次）。`filter` 為 `--debug` 的值
/// （`Some("")` ＝ 只給 `--debug`）；兩者皆 None 時不啟用。
/// 回傳要印出的警告；`--debug-file` 無法開啟時回傳 Err。
pub fn init(filter: Option<&str>, file: Option<&Path>) -> Result<Vec<String>, String> {
    if filter.is_none() && file.is_none() {
        return Ok(Vec::new());
    }
    let mut warnings = Vec::new();
    let filter = match filter.map(DebugFilter::parse).unwrap_or(Ok(DebugFilter::All)) {
        Ok(f) => f,
        Err(w) => {
            warnings.push(w);
            DebugFilter::All
        }
    };
    let out = match file {
        Some(path) => Some(Mutex::new(open_log_file(path)?)),
        None => None,
    };
    let config = DebugConfig { filter, file: file.map(Path::to_path_buf) };
    let _ = STATE.set(DebugState { config, out });
    Ok(warnings)
}

fn open_log_file(path: &Path) -> Result<File, String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("--debug-file: cannot create {}: {e}", parent.display()))?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("--debug-file: cannot open {}: {e}", path.display()))
}

/// 偵錯模式是否啟用。
pub fn is_enabled() -> bool {
    STATE.get().is_some()
}

/// 目前的偵錯設定（未啟用為 None）。
pub fn config() -> Option<&'static DebugConfig> {
    STATE.get().map(|s| &s.config)
}

/// 該類別目前是否輸出。
pub fn enabled_for(category: &str) -> bool {
    STATE.get().is_some_and(|s| s.config.filter.allows(category))
}

/// 目前偵錯狀態文字（`/debug` 用）。
pub fn status() -> String {
    DebugConfig::status_text(config())
}

/// `--debug-file` 的另一個檔案 handle（供既有 sink，例如權限分類器，寫同一檔）。
pub fn file_handle() -> Option<File> {
    STATE.get()?.out.as_ref()?.lock().ok()?.try_clone().ok()
}

/// 格式化一條偵錯行（不含換行）。
pub fn format_line(category: &str, message: &str) -> String {
    let ts = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    format!("{ts} [DEBUG] [{category}] {message}")
}

/// 寫入一條偵錯行；未啟用或類別被過濾時不做事。
pub fn log(category: &str, message: impl AsRef<str>) {
    log_with(category, || message.as_ref().to_string());
}

/// 同 [`log`]，訊息延後組裝（未輸出時不付格式化成本，NFR-016-04）。
pub fn log_with(category: &str, message: impl FnOnce() -> String) {
    let Some(state) = STATE.get() else { return };
    if !state.config.filter.allows(category) {
        return;
    }
    let line = format!("{}\n", format_line(category, &message()));
    match &state.out {
        Some(f) => {
            if let Ok(mut g) = f.lock() {
                let _ = g.write_all(line.as_bytes());
            }
        }
        None => {
            eprint!("{line}");
            crate::terminal_output::note();
        }
    }
}

#[cfg(test)]
mod tests;
