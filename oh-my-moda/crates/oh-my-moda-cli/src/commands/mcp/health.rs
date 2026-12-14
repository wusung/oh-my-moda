use super::config::McpServerConfig;
use std::time::Duration;
use tokio::process::Command;

/// `list`/`get` 健康檢查的逾時上限（NFR-066-03 建議 5 秒）。
const HEALTH_TIMEOUT_SECS: u64 = 5;

/// 健康檢查結果。
pub(crate) enum HealthStatus {
    /// 伺服器可達。
    Ok,
    /// 不可達，`String` 為原因（逾時、連線錯誤、命令結束狀態…）。
    Unreachable(String),
}

/// 對單一 MCP 伺服器執行健康檢查。
/// - http/sse：以 reqwest GET 伺服器 URL，5 秒逾時。
/// - stdio：啟動命令，5 秒內結束且退出碼為 0 視為可達。
/// 未核准的伺服器不應由本函式檢查（NFR-066-02 fail-closed，由呼叫者跳過）。
///
/// 每次檢查都有上限，逾時回傳 `Unreachable` 而不阻塞整個命令。
pub(crate) async fn check(cfg: &McpServerConfig) -> HealthStatus {
    match cfg.transport.as_str() {
        "http" | "sse" => check_http(cfg).await,
        "stdio" => check_stdio(cfg).await,
        t => HealthStatus::Unreachable(format!("不支援的傳輸方式 '{t}'")),
    }
}

async fn check_http(cfg: &McpServerConfig) -> HealthStatus {
    let url = match cfg.url.as_deref() {
        Some(u) if !u.is_empty() => u,
        _ => return HealthStatus::Unreachable("缺少伺服器 URL".to_string()),
    };
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(HEALTH_TIMEOUT_SECS))
        .build()
    {
        Ok(c) => c,
        Err(e) => return HealthStatus::Unreachable(format!("建立 HTTP client 失敗：{e}")),
    };
    match tokio::time::timeout(
        Duration::from_secs(HEALTH_TIMEOUT_SECS),
        client.get(url).send(),
    )
    .await
    {
        Ok(Ok(resp)) if resp.status().is_success() => HealthStatus::Ok,
        Ok(Ok(resp)) => HealthStatus::Unreachable(format!("HTTP {}", resp.status())),
        Ok(Err(e)) => HealthStatus::Unreachable(format!("連線錯誤：{e}")),
        Err(_) => HealthStatus::Unreachable(format!("逾時（{HEALTH_TIMEOUT_SECS} 秒）")),
    }
}

async fn check_stdio(cfg: &McpServerConfig) -> HealthStatus {
    let Some(cmd) = &cfg.command else {
        return HealthStatus::Unreachable("stdio 伺服器缺少 command".to_string());
    };
    let mut command = Command::new(cmd);
    command
        .args(&cfg.args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => return HealthStatus::Unreachable(format!("啟動失敗：{e}")),
    };
    match tokio::time::timeout(Duration::from_secs(HEALTH_TIMEOUT_SECS), child.wait()).await {
        Ok(Ok(status)) if status.success() => HealthStatus::Ok,
        Ok(Ok(status)) => HealthStatus::Unreachable(format!("命令結束狀態 {status}")),
        Ok(Err(e)) => HealthStatus::Unreachable(format!("等待失敗：{e}")),
        Err(_) => {
            let _ = child.start_kill();
            HealthStatus::Unreachable(format!("逾時（{HEALTH_TIMEOUT_SECS} 秒）"))
        }
    }
}
