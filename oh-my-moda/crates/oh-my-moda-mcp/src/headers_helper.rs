//! `headersHelper` 執行器（REQ-396）。
//! 以 `sh -c` 執行命令，捕捉 stdout（上限 64 KB），捨棄 stderr，10 秒逾時後終止整個行程群組。
//! 執行器本身不做信任判定：呼叫端依來源與資料夾信任決定是否執行。

use oh_my_moda_config::env::subprocess::sensitive_tokio_command;
use std::process::Stdio;
use std::time::Duration;

/// `headersHelper` 的執行結果。
#[derive(Debug, Clone)]
pub struct HelperOutput {
    pub headers: std::collections::BTreeMap<String, String>,
}

/// `headersHelper` 的錯誤類別。僅用於警告訊息，不含命令內容。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperErrorKind {
    /// 命令無法啟動。
    StartFailed,
    /// 結束碼非 0。
    NonZeroExit,
    /// 超過 10 秒逾時。
    Timeout,
    /// 輸出超過 64 KB。
    OutputTooLarge,
    /// 輸出不是 JSON 物件。
    NotJsonObject,
    /// 值不是字串。
    ValueNotString,
    /// 無輸出。
    EmptyOutput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HelperError {
    pub(crate) kind: HelperErrorKind,
}

/// 標準輸出上限（64 KB，FR-396-09、OQ-5）。
const MAX_OUTPUT_BYTES: usize = 64 * 1024;
/// `headersHelper` 執行逾時（10 秒，FR-396-09）。
const HELPER_TIMEOUT_SECS: u64 = 10;

/// 執行 `headersHelper` 命令。
///
/// `command` 以 `sh -c` 執行；`cwd` 為工作目錄；`extra_env` 為額外設定的
/// 環境變數（`CLAUDE_CODE_MCP_SERVER_NAME`、`CLAUDE_CODE_MCP_SERVER_URL`）；
/// `remove_vars` 為從繼承環境中移除的變數名稱。
///
/// 失敗時全部輸出皆被丟棄，呼叫端改用靜態 `headers` 連線（FR-396-10）。
pub async fn run(
    command: &str,
    cwd: &std::path::Path,
    extra_env: &[(String, String)],
    remove_vars: &[&str],
) -> Result<HelperOutput, HelperError> {
    let mut cmd = sensitive_tokio_command("sh");
    cmd.arg("-c").arg(command);
    cmd.current_dir(cwd);
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::null());

    // 移除敏感環境變數，再設定額外變數。
    for var in remove_vars {
        cmd.env_remove(var);
    }
    for (k, v) in extra_env {
        cmd.env(k, v);
    }

    // 建立新的行程群組，讓逾時時可終止整個群組（FR-396-09）。
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(_) => return Err(HelperError { kind: HelperErrorKind::StartFailed }),
    };
    let pid = child.id();

    // `wait_with_output()` 會取得 `child` 的所有權，故先移入 future 再套用逾時。
    let wait_future = child.wait_with_output();
    let result = tokio::time::timeout(Duration::from_secs(HELPER_TIMEOUT_SECS), wait_future).await;

    match result {
        Ok(Ok(output)) => parse_output(output),
        Ok(Err(_)) => Err(HelperError { kind: HelperErrorKind::StartFailed }),
        Err(_) => {
            // 逾時：終止整個行程群組（FR-396-09）。
            // `child` 已被 `wait_with_output()` 移動，無法再 `wait()`；
            // 行程群組已被 kill，殭行程會由父行程退出時清理。
            if let Some(pid) = pid {
                #[cfg(unix)]
                unsafe {
                    libc::killpg(pid as i32, libc::SIGTERM)
                };
                #[cfg(not(unix))]
                let _ = pid;
            }
            // 短暫寬限後以 SIGKILL 補上
            tokio::time::sleep(Duration::from_millis(500)).await;
            if let Some(pid) = pid {
                #[cfg(unix)]
                unsafe {
                    libc::killpg(pid as i32, libc::SIGKILL)
                };
            }
            Err(HelperError { kind: HelperErrorKind::Timeout })
        }
    }
}

/// 解析 helper 的輸出：JSON 物件，值全為字串。
fn parse_output(output: std::process::Output) -> Result<HelperOutput, HelperError> {
    let stdout = output.stdout;
    if !output.status.success() {
        return Err(HelperError { kind: HelperErrorKind::NonZeroExit });
    }
    if stdout.len() > MAX_OUTPUT_BYTES {
        return Err(HelperError { kind: HelperErrorKind::OutputTooLarge });
    }
    if stdout.is_empty() {
        return Err(HelperError { kind: HelperErrorKind::EmptyOutput });
    }
    let text = String::from_utf8_lossy(&stdout);
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return Err(HelperError { kind: HelperErrorKind::NotJsonObject }),
    };
    let obj = match value {
        serde_json::Value::Object(map) => map,
        _ => return Err(HelperError { kind: HelperErrorKind::NotJsonObject }),
    };
    let mut headers = std::collections::BTreeMap::new();
    for (k, v) in obj {
        match v {
            serde_json::Value::String(s) => {
                headers.insert(k, s);
            }
            _ => return Err(HelperError { kind: HelperErrorKind::ValueNotString }),
        }
    }
    if headers.is_empty() {
        return Err(HelperError { kind: HelperErrorKind::EmptyOutput });
    }
    Ok(HelperOutput { headers })
}

/// 將 helper 回傳的標頭合併到靜態標頭中。同名標頭（不分大小寫）以 helper 為準。
/// 保留字標頭（REQ-319 FR-319-06 加上 Host、Content-Length…）不被覆寫。
pub(crate) fn merge_headers(
    static_headers: &std::collections::BTreeMap<String, String>,
    helper_headers: &std::collections::BTreeMap<String, String>,
) -> std::collections::BTreeMap<String, String> {
    let mut merged = static_headers.clone();
    for (name, value) in helper_headers {
        let lower = name.to_ascii_lowercase();
        if is_reserved(&lower) {
            continue;
        }
        // 移除不分大小寫的同名現有標頭。
        merged.retain(|k, _| k.to_ascii_lowercase() != lower);
        merged.insert(name.clone(), value.clone());
    }
    merged
}

/// ommd 自己決定、設定不得覆寫的標頭（小寫）。
fn is_reserved(lower: &str) -> bool {
    matches!(
        lower,
        "accept"
            | "content-type"
            | "mcp-session-id"
            | "mcp-protocol-version"
            | "mcp-method"
            | "mcp-name"
            | "host"
            | "content-length"
            | "transfer-encoding"
            | "connection"
    ) || lower.starts_with("mcp-param-")
}

#[cfg(test)]
mod tests;
