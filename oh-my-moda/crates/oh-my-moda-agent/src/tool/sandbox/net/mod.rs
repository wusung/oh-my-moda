//! 沙箱網路（SA-336，FR-073-03、FR-073-10）。
//!
//! 每個沙箱命令：bwrap 建立新的網路命名空間（`--unshare-net`）→ 沙箱內的啟動程式（[`launcher`]）建立
//! 本機 listener、以 `SCM_RIGHTS` 傳回 ommd → ommd 在沙箱外對它 `accept`（[`proxy`]），依 [`rules`] 判斷每個連線。
//! 不建立橋接行程；socket 過濾（[`seccomp`]）由 bwrap `--seccomp` 套用。

use std::sync::Arc;

use oh_my_moda_config::settings::sandbox::SandboxSettings;
use oh_my_moda_config::settings::PermissionMode;

pub mod launcher;
pub mod proxy;
pub mod rules;
pub mod seccomp;
pub mod setup;

/// 一個命令的網路政策快照（命令啟動時固定；會話中切換權限模式不影響已啟動的命令）。
#[derive(Debug, Clone)]
pub struct Policy {
    pub rules: rules::Rules,
    pub mode: PermissionMode,
    /// 上游 proxy；有值時，非直接連線的目標經它連出，此時無法在本機解析目標（見 [`proxy`]）。
    pub upstream: Option<proxy::Upstream>,
    /// `NO_PROXY` 的項目（小寫）；符合者直接連線。
    pub no_proxy: Vec<String>,
}

impl Policy {
    /// 由設定與當下的權限模式建立。`sandbox.network.proxy` 優先，其次是 ommd 的 `HTTPS_PROXY`、`HTTP_PROXY`。
    pub fn new(settings: &SandboxSettings, mode: PermissionMode) -> Arc<Self> {
        let upstream = settings
            .network
            .proxy
            .as_deref()
            .and_then(proxy::Upstream::parse)
            .or_else(|| env_first(&["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"]).and_then(|v| proxy::Upstream::parse(&v)));
        let no_proxy = env_first(&["NO_PROXY", "no_proxy"])
            .map(|v| v.split(',').map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()).collect())
            .unwrap_or_default();
        Arc::new(Self { rules: rules::Rules::from_settings(settings), mode, upstream, no_proxy })
    }

    /// 目標是否直接連線（不經上游 proxy）：沒有上游、localhost 類名稱、回送位址，或符合 `NO_PROXY`。
    pub fn is_direct(&self, host: &rules::Host) -> bool {
        self.upstream.is_none()
            || rules::is_localhost_class(&host.name)
            || host.ip.is_some_and(|ip| ip.to_canonical().is_loopback())
            || self.no_proxy_matches(&host.name)
    }

    fn no_proxy_matches(&self, name: &str) -> bool {
        self.no_proxy.iter().any(|entry| {
            if entry == "*" {
                return true;
            }
            let entry = entry.trim_start_matches('*').trim_start_matches('.');
            !entry.is_empty() && (name == entry || name.ends_with(&format!(".{entry}")))
        })
    }
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.trim().is_empty()))
}
