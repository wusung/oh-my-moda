//! `apiKeyHelper`：由 settings `apiKeyHelper` 指定的 shell 命令，在請求前動態產生 API 憑證（REQ-181）。
//!
//! - 僅支援 Unix `/bin/sh -c`（FR-181-02，Windows `cmd` 不實作；Windows 編譯用 stub，運行回錯誤）。
//! - 僅 managed / user / custom（`OMMD_SETTINGS_FILE`）層來源執行；project / project-local 不執行（FR-181-07）。
//! - 輸出僅存記憶體快取，預設 5 分鐘，`CLAUDE_CODE_API_KEY_HELPER_TTL_MS` 可覆寫（FR-181-03）。
//! - 同一快取週期內多個並發請求同時 miss 時，helper 只執行一次；失敗結果也讓排隊請求共享（single-flight，FR-181-10）。
//! - 執行逾時 30 秒，以 process group（setsid + killpg）殺整組（含孫行程），三次嘗試間固定 100ms，失敗回明確錯誤且不落回其他憑證來源（FR-181-05）。
//! - 每次執行於 debug log 記錄原因／耗時／結果，不記錄憑證內容（FR-181-09）。helper 執行超過 10 秒印慢速警告（FR-181-06）。

use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use std::process::Stdio;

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
/// 接受科學記號與底線分隔（如 `2e5`、`300_000`），對齊 CC；解析失敗或超出 u64 範圍則用預設值（不得 panic）。
pub fn ttl_from_env() -> u64 {
    let raw = match std::env::var("CLAUDE_CODE_API_KEY_HELPER_TTL_MS") {
        Ok(v) if !v.is_empty() => v,
        _ => return DEFAULT_TTL_MS,
    };
    let cleaned = raw.replace('_', "");
    let Ok(v) = cleaned.parse::<f64>() else {
        return DEFAULT_TTL_MS;
    };
    if !v.is_finite() || v <= 0.0 {
        return DEFAULT_TTL_MS;
    }
    if v > u64::MAX as f64 {
        // 超大 TTL 不得以 `as u64` 溢位 panic；回預設值。
        return DEFAULT_TTL_MS;
    }
    v as u64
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

/// 快取狀態：成功值或最後一次失敗，皆帶過期時間。
/// 失敗結果也快取，讓同一快取週期內的排隊請求共享同一次失敗（FR-181-10）。
/// Debug 刻意遮蔽 `value`（快取中的憑證不得透過 `{:?}` 洩漏，FR-181-09）。
struct HelperCache {
    value: Option<String>,
    expires_at: Option<Instant>,
    error: Option<(HelperError, Instant)>,
}

impl HelperCache {
    fn new() -> Self {
        Self { value: None, expires_at: None, error: None }
    }

    /// 傳回尚未過期的成功值。
    fn hit(&self) -> Option<String> {
        if let Some(ref value) = self.value
            && let Some(expires) = self.expires_at
            && expires > Instant::now()
        {
            return Some(value.clone());
        }
        None
    }

    /// 傳回尚未過期的失敗錯誤。
    fn error_hit(&self) -> Option<HelperError> {
        self.error
            .as_ref()
            .filter(|(_, expires)| *expires > Instant::now())
            .map(|(e, _)| e.clone())
    }
}

impl std::fmt::Debug for HelperCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HelperCache")
            // 快取中的憑證值不得透過 Debug 洩漏（FR-181-09）。
            .field("value", &self.value.as_ref().map(|_| "<cached>"))
            .field("expires_at", &self.expires_at)
            .field("error", &self.error.as_ref().map(|(e, _)| e))
            .finish()
    }
}

/// apiKeyHelper 執行器：持有命令字串、TTL、來源層級與記憶體快取。
/// Debug 刻意不印快取內容（FR-181-09）。
pub struct ApiKeyHelper {
    command: Option<String>,
    ttl_ms: u64,
    source_layer: Option<String>,
    cache: Mutex<HelperCache>,
    /// single-flight：執行期間持有此鎖，其餘請求阻塞後命中快取（或共享失敗，FR-181-10）。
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
            cache: Mutex::new(HelperCache::new()),
            executing: Mutex::new(()),
            warned_ignored: OnceLock::new(),
        }
    }

    /// 解析憑證。`reason` 為觸發原因（initial / ttl / 401 / 403 / jwt-expired），僅用於稽核日誌。
    /// 回傳 `Ok(Some(key))` 成功、`Ok(None)` 未設定/來源不允許/快取命中無值、`Err` 執行失敗。
    pub fn resolve(&self, reason: &str) -> Result<Option<String>, HelperError> {
        let command = match self.command.as_deref() {
            Some(c) if !c.trim().is_empty() => c,
            // 純空白命令視為未設定（FR-181-01、第 6 點）。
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

        // 快取命中（成功或共享失敗，FR-181-02／FR-181-10，NFR-181-02）。
        {
            let g = self.cache.lock().unwrap_or_else(|e| panic!("cache lock poisoned: {e}"));
            if let Some(value) = g.hit() {
                return Ok(Some(value));
            }
            if let Some(err) = g.error_hit() {
                return Err(err);
            }
        }

        let key = self.run_helper(command, reason)?;
        Ok(Some(key))
    }

    /// 執行 helper（含 single-flight、重試、逾時）。
    fn run_helper(&self, command: &str, reason: &str) -> Result<String, HelperError> {
        // single-flight：取得執行鎖，其餘請求會在此阻塞，之後命中快取或共享失敗（FR-181-10）。
        let _guard = self.executing.lock().unwrap_or_else(|e| panic!("executing lock poisoned: {e}"));

        // double-checked locking：等待期間另一執行緒可能已更新快取（成功或失敗）。
        {
            let g = self.cache.lock().unwrap_or_else(|e| panic!("cache lock poisoned: {e}"));
            if let Some(value) = g.hit() {
                return Ok(value);
            }
            if let Some(err) = g.error_hit() {
                return Err(err);
            }
        }

        let mut last_err: Option<HelperError> = None;
        for attempt in 1..=MAX_ATTEMPTS {
            let started = Instant::now();
            match Self::run_once(command) {
                Ok(output) => {
                    let trimmed = output.trim_end_matches(['\n', '\r']).to_string();
                    if trimmed.is_empty() {
                        last_err = Some(HelperError::Empty);
                    } else {
                        let elapsed = started.elapsed().as_secs();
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
                    let _elapsed = started.elapsed();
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
        let err = last_err.expect("at least one attempt ran");
        // 失敗結果快取，讓同一快取週期內的排隊請求共享（FR-181-10）。
        self.write_error(&err);
        Err(err)
    }

    /// 執行單次 `/bin/sh -c <command>`，capture stdout（逾時則 kill 整個 process group）。
    #[cfg(unix)]
    fn run_once(command: &str) -> Result<String, HelperError> {
        use std::os::unix::process::CommandExt;
        let mut cmd = std::process::Command::new("/bin/sh");
        cmd.arg("-c").arg(command);
        cmd.stdin(Stdio::null()); // helper 的 stdin 不連任何東西（FR-181-02、NFR-181-01）
        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::piped());
        // 讓 helper 成為新 session／行程群組領導者，逾時可 kill 整組（含孫行程）。
        // SAFETY: 閉包在 fork 後、exec 前執行，只呼叫 async-signal-safe 的 setsid。
        unsafe { cmd.pre_exec(|| { libc::setsid(); Ok(()) }) };
        let mut child = cmd.spawn().map_err(|e| HelperError::Io(e.to_string()))?;
        let pid = child.id();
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
                    // 逾時殺整組：背景執行緒不再持 child 鎖，killpg 能執行（原本鎖被 background thread 持有導致 kill 不執行）。
                    let _ = unsafe { libc::killpg(pid as libc::pid_t, libc::SIGKILL) };
                }
                let _ = _handle.join();
                Err(HelperError::Timeout)
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                Err(HelperError::Io("helper thread disconnected".to_string()))
            }
        }
    }

    /// 非 Unix 平台（Windows）：不實作 `cmd /c`（OQ-6），編譯用 stub，運行回錯誤。
    #[cfg(not(unix))]
    fn run_once(_command: &str) -> Result<String, HelperError> {
        Err(HelperError::Io(
            "apiKeyHelper: only Unix /bin/sh -c is supported; Windows cmd /c is not implemented".to_string(),
        ))
    }

    /// 寫入成功快取（TTL 後過期）。
    fn write_cache(&self, value: &str) {
        let mut g = self.cache.lock().unwrap_or_else(|e| panic!("cache lock poisoned: {e}"));
        g.value = Some(value.to_string());
        g.expires_at = Some(Instant::now() + Duration::from_millis(self.ttl_ms));
        g.error = None; // 成功後清除先前的失敗快取
    }

    /// 寫入失敗快取（TTL 後過期，讓排隊請求共享失敗，FR-181-10）。
    fn write_error(&self, err: &HelperError) {
        let mut g = self.cache.lock().unwrap_or_else(|e| panic!("cache lock poisoned: {e}"));
        g.error = Some((err.clone(), Instant::now() + Duration::from_millis(self.ttl_ms)));
        g.value = None;
        g.expires_at = None;
    }

    /// project-scoped 忽略警告只印一次（FR-181-07：stderr 一行）。
    fn warn_ignored_once(&self, layer: &str) {
        if self.warned_ignored.set(()).is_ok() {
            eprintln!("apiKeyHelper ignored (project-scoped source requires trust)");
        }
        let _ = layer;
    }
}

impl Default for ApiKeyHelper {
    fn default() -> Self {
        Self::new(None, DEFAULT_TTL_MS, None)
    }
}

impl std::fmt::Debug for ApiKeyHelper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApiKeyHelper")
            .field("command", &self.command.as_deref())
            .field("ttl_ms", &self.ttl_ms)
            .field("source_layer", &self.source_layer)
            // cache 的憑證值由 HelperCache::Debug 遮蔽（FR-181-09）。
            .field("cache", &self.cache)
            .finish()
    }
}

#[cfg(test)]
mod tests;
