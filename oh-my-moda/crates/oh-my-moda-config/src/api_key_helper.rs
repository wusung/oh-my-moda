//! `apiKeyHelper`：由 settings `apiKeyHelper` 指定的 shell 命令，在請求前動態產生 API 憑證（REQ-181）。
//!
//! - 僅支援 Unix `/bin/sh -c`（FR-181-02，Windows `cmd` 不實作）。
//! - 僅 managed / user / custom（`OMMD_SETTINGS_FILE`）層來源執行；project / project-local 不執行（FR-181-07）。
//! - 輸出僅存記憶體快取，預設 5 分鐘，`CLAUDE_CODE_API_KEY_HELPER_TTL_MS` 可覆寫（FR-181-03）。
//! - 同一快取週期內多個並發請求同時 miss 時，helper 只執行一次（single-flight，FR-181-10）。
//! - 執行逾時 30 秒，三次嘗試間固定 100ms，失敗回明確錯誤且不落回其他憑證來源（FR-181-05）。
//! - 每次執行於 debug log 記錄原因／耗時／結果，不記錄憑證內容（FR-181-09）。

use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::debug;

/// 預設 TTL：5 分鐘（毫秒，對齊 CC）。
const DEFAULT_TTL_MS: u64 = 5 * 60 * 1000;
/// helper 執行逾時上限（秒；NFR-181-05）。
const TIMEOUT_SEC: u64 = 30;
/// 慢速警告門檻（秒；FR-181-06）。
const SLOW_WARN_SEC: u64 = 10;
/// 三次嘗試間固定間隔（毫秒；OQ-1）。
const RETRY_INTERVAL_MS: u64 = 100;
/// 最多嘗試次數（OQ-1）。
const MAX_ATTEMPTS: u32 = 3;

/// 來源層級是否允許執行 helper（FR-181-07：僅 managed / user / custom 層）。
fn layer_allows(layer: &str) -> bool {
    matches!(layer, "managed" | "user" | "custom")
}

/// 從 `CLAUDE_CODE_API_KEY_HELPER_TTL_MS` 讀取 TTL（毫秒）。
/// 接受科學記號與底線分隔（如 `2e5`、`300_000`），對齊 CC；解析失敗則用預設值。
pub fn ttl_from_env() -> u64 {
    let raw = match std::env::var("CLAUDE_CODE_API_KEY_HELPER_TTL_MS") {
        Ok(v) if !v.is_empty() => v,
        _ => return DEFAULT_TTL_MS,
    };
    let cleaned = raw.replace('_', "");
    match cleaned.parse::<f64>() {
        Ok(v) if v.is_finite() && v > 0.0 => v as u64,
        _ => DEFAULT_TTL_MS,
    }
}

/// helper 執行失敗類別。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelperError {
    /// 子行程非零退出。
    Exit { code: Option<i32> },
    /// 執行逾時。
    Timeout,
    /// 子行程輸出為空。
    Empty,
    /// 無法產生子行程。
    Io(String),
}

impl std::fmt::Display for HelperError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HelperError::Exit { code } => write!(
                f,
                "apiKeyHelper failed: exit {}",
                code.map(|c| c.to_string()).unwrap_or_else(|| "signal".to_string())
            ),
            HelperError::Timeout => write!(f, "apiKeyHelper failed: timeout after {TIMEOUT_SEC}s"),
            HelperError::Empty => write!(f, "apiKeyHelper failed: empty output"),
            HelperError::Io(e) => write!(f, "apiKeyHelper failed: {e}"),
        }
    }
}

impl std::error::Error for HelperError {}

/// 快取狀態。
#[derive(Debug)]
struct HelperCache {
    value: Option<String>,
    expires_at: Option<Instant>,
}

/// apiKeyHelper 執行器：持有命令字串、TTL、來源層級與記憶體快取。
#[derive(Debug)]
pub struct ApiKeyHelper {
    command: Option<String>,
    ttl_ms: u64,
    source_layer: Option<String>,
    cache: Mutex<HelperCache>,
    /// single-flight：執行期間持有此鎖，其餘請求阻塞後命中快取（FR-181-10）。
    executing: Mutex<()>,
    /// project-scoped 忽略警告只印一次。
    warned_ignored: OnceLock<()>,
}

impl ApiKeyHelper {
    /// 建立執行器。`command` 為 None 代表未設定 `apiKeyHelper`。
    pub fn new(command: Option<String>, ttl_ms: u64, source_layer: Option<&str>) -> Self {
        Self {
            command,
            ttl_ms,
            source_layer: source_layer.map(str::to_string),
            cache: Mutex::new(HelperCache { value: None, expires_at: None }),
            executing: Mutex::new(()),
            warned_ignored: OnceLock::new(),
        }
    }

    /// 解析憑證。`reason` 為觸發原因（initial / ttl / 401 / 403 / jwt-expired），僅用於稽核日誌。
    /// 回傳 `Ok(Some(key))` 成功、`Ok(None)` 未設定/來源不允許/快取命中無值、`Err` 執行失敗。
    pub fn resolve(&self, reason: &str) -> Result<Option<String>, HelperError> {
        let command = match self.command.as_deref() {
            Some(c) if !c.is_empty() => c,
            _ => return Ok(None),
        };

        // 來源限制：僅 managed / user / custom 層執行（FR-181-07）。
        let allowed = self.source_layer.as_deref().map_or(false, layer_allows);
        if !allowed {
            if let Some(layer) = &self.source_layer {
                self.warn_ignored_once(layer);
                crate::debug::log(
                    "api_key_helper",
                    format!(
                        "apiKeyHelper ignored (project-scoped source requires trust), layer={layer}, reason={reason}"
                    ),
                );
            }
            return Ok(None);
        }

        // 快取命中（FR-181-02、NFR-181-02：TTL 未過期時不重跑）。
        {
            let g = self.cache.lock().unwrap_or_else(|e| panic!("cache lock poisoned: {e}"));
            if let Some(ref value) = g.value
                && let Some(expires) = g.expires_at
                && expires > Instant::now()
            {
                return Ok(Some(value.clone()));
            }
        }

        let key = self.run_helper(command, reason)?;
        Ok(Some(key))
    }

    /// 執行 helper（含 single-flight、重試、逾時）。
    fn run_helper(&self, command: &str, reason: &str) -> Result<String, HelperError> {
        // single-flight：取得執行鎖，其餘請求會在此阻塞，之後命中快取（FR-181-10）。
        let _guard = self.executing.lock().unwrap_or_else(|e| panic!("executing lock poisoned: {e}"));

        // double-checked locking：等待期間另一執行緒可能已更新快取。
        {
            let g = self.cache.lock().unwrap_or_else(|e| panic!("cache lock poisoned: {e}"));
            if let Some(ref value) = g.value
                && let Some(expires) = g.expires_at
                && expires > Instant::now()
            {
                return Ok(value.clone());
            }
        }

        let mut last_err: Option<HelperError> = None;
        for attempt in 1..=MAX_ATTEMPTS {
            match Self::run_once(command) {
                Ok(output) => {
                    let trimmed = output.trim_end_matches(['\n', '\r']).to_string();
                    if trimmed.is_empty() {
                        last_err = Some(HelperError::Empty);
                    } else {
                        let elapsed = Self::now_elapsed();
                        if elapsed > SLOW_WARN_SEC {
                            crate::debug::log(
                                "api_key_helper",
                                format!("apiKeyHelper slow: {elapsed}s, reason={reason}"),
                            );
                        }
                        self.write_cache(&trimmed);
                        crate::debug::log(
                            "api_key_helper",
                            format!(
                                "apiKeyHelper executed: layer={layer}, reason={reason}, elapsed={elapsed}s, result=ok",
                                layer = self.source_layer.as_deref().unwrap_or("-"),
                                elapsed = elapsed
                            ),
                        );
                        return Ok(trimmed);
                    }
                }
                Err(err) => {
                    last_err = Some(err.clone());
                    crate::debug::log(
                        "api_key_helper",
                        format!(
                            "apiKeyHelper executed: layer={layer}, reason={reason}, attempt={attempt}, result=fail ({err})",
                            layer = self.source_layer.as_deref().unwrap_or("-"),
                            err = err
                        ),
                    );
                }
            }
            if attempt < MAX_ATTEMPTS {
                thread::sleep(Duration::from_millis(RETRY_INTERVAL_MS));
            }
        }
        Err(last_err.expect("at least one attempt ran"))
    }

    /// 執行單次 `/bin/sh -c <command>`，capture stdout（逾時則 kill 子行程）。
    fn run_once(command: &str) -> Result<String, HelperError> {
        let mut child = std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(command)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| HelperError::Io(e.to_string()))?;
        let child = Arc::new(Mutex::new(Some(child)));
        let child2 = child.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let _handle = thread::spawn(move || {
            let mut g = child2.lock().unwrap_or_else(|e| panic!("child lock poisoned: {e}"));
            let child = g.take().expect("child taken");
            let _ = tx.send(child.wait_with_output());
        });
        match rx.recv_timeout(Duration::from_secs(TIMEOUT_SEC)) {
            Ok(Ok(output)) => {
                if output.status.success() {
                    let out = String::from_utf8_lossy(&output.stdout).to_string();
                    Ok(out)
                } else {
                    Err(HelperError::Exit { code: output.status.code() })
                }
            }
            Ok(Err(e)) => Err(HelperError::Io(e.to_string())),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                let mut g = child.lock().unwrap_or_else(|e| panic!("child lock poisoned: {e}"));
                if let Some(mut c) = g.take() {
                    let _ = c.kill();
                }
                let _ = _handle.join();
                Err(HelperError::Timeout)
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                Err(HelperError::Io("helper thread disconnected".to_string()))
            }
        }
    }

    /// 寫入快取（TTL 後過期）。
    fn write_cache(&self, value: &str) {
        let mut g = self.cache.lock().unwrap_or_else(|e| panic!("cache lock poisoned: {e}"));
        g.value = Some(value.to_string());
        g.expires_at = Some(Instant::now() + Duration::from_millis(self.ttl_ms));
    }

    /// project-scoped 忽略警告只印一次（FR-181-07：stderr 一行）。
    fn warn_ignored_once(&self, layer: &str) {
        if self.warned_ignored.set(()).is_ok() {
            eprintln!("apiKeyHelper ignored (project-scoped source requires trust)");
        }
        let _ = layer;
    }

    #[allow(dead_code)]
    fn now_elapsed() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

impl Default for ApiKeyHelper {
    fn default() -> Self {
        Self::new(None, DEFAULT_TTL_MS, None)
    }
}

#[cfg(test)]
mod tests;
