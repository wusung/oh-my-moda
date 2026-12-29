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
pub mod report;
pub mod rules;
pub mod seccomp;
pub mod setup;

/// 一個命令的網路政策快照（命令啟動時固定；會話中切換權限模式不影響已啟動的命令）。
pub struct Policy {
    pub rules: rules::Rules,
    pub mode: PermissionMode,
    /// 上游 proxy；有值時，非直接連線的目標經它連出，此時無法在本機解析目標（見 [`proxy`]）。
    pub upstream: Option<proxy::Upstream>,
    /// `NO_PROXY` 的項目（小寫）；符合者直接連線。
    pub no_proxy: Vec<String>,
    /// 可在測試中替換的解析函式；預設為真實的 DNS 查詢。
    pub resolve: proxy::ResolveFn,
}

impl Clone for Policy {
    fn clone(&self) -> Self {
        Self {
            rules: self.rules.clone(),
            mode: self.mode,
            upstream: self.upstream.clone(),
            no_proxy: self.no_proxy.clone(),
            resolve: self.resolve.clone(),
        }
    }
}

impl std::fmt::Debug for Policy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Policy")
            .field("rules", &self.rules)
            .field("mode", &self.mode)
            .field("upstream", &self.upstream)
            .field("no_proxy", &self.no_proxy)
            .field("resolve", &"<fn>")
            .finish()
    }
}

impl Policy {
    /// 由設定與當下的權限模式建立。`sandbox.network.proxy` 優先，其次是 ommd 的 `HTTPS_PROXY`、`HTTP_PROXY`。
    /// 設定或環境變數有值但無法解析時回錯誤（命令不執行，SA-336 審查 3）；錯誤訊息不含設定值（可能含密碼）。
    pub fn new(settings: &SandboxSettings, mode: PermissionMode) -> Result<Arc<Self>, String> {
        let upstream = match settings.network.proxy.as_deref() {
            Some(raw) => Some(proxy::Upstream::parse(raw).map_err(|e| format!("sandbox.network.proxy：{e}"))?),
            None => match env_first(&["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"]) {
                Some((key, value)) => Some(proxy::Upstream::parse(&value).map_err(|e| format!("{key}：{e}"))?),
                None => None,
            },
        };
        let no_proxy = env_first(&["NO_PROXY", "no_proxy"])
            .map(|(_, v)| v.split(',').map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()).collect())
            .unwrap_or_default();
        Ok(Arc::new(Self {
            rules: rules::Rules::from_settings(settings),
            mode,
            upstream,
            no_proxy,
            resolve: Arc::new(proxy::real_resolve),
        }))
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

/// 第一個有值的環境變數（鍵名與值）。
fn env_first(keys: &[&str]) -> Option<(String, String)> {
    keys.iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.trim().is_empty()).map(|v| (k.to_string(), v)))
}
