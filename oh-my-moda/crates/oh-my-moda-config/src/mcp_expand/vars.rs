//! 變數來源（FR-299-03）。

/// 展開時查詢變數的介面。空字串算已設定。
pub trait VarSource {
    fn get(&self, name: &str) -> Option<String>;

    /// `get` 沒有值、也沒有 `:-default` 時的補值；只有政策的規則端使用（REQ-115 FR-115-12）。
    fn fallback(&self, _name: &str) -> Option<String> {
        None
    }

    /// 值不是機密，不需要在伺服器輸出中換回變數名稱（外掛的路徑變數）。
    fn is_public(&self, _name: &str) -> bool {
        false
    }
}

/// ommd 的啟動環境，不含設定檔的 `env`（FR-297-11）；政策的規則端使用。
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LaunchEnv;

impl VarSource for LaunchEnv {
    fn get(&self, name: &str) -> Option<String> {
        crate::settings_env::launch_var(name)
    }
}

/// 啟動環境加上使用者層、`--settings`、managed 層的 `env`。
struct AppliedEnv;

impl VarSource for AppliedEnv {
    fn get(&self, name: &str) -> Option<String> {
        crate::settings_env::effective_var(name)
    }
}

/// 伺服器設定值的變數來源，所有展開都由此取得。
/// 專案層與 local 層的 `env` 永遠不得加入（FR-299-03）。
pub fn server_vars() -> impl VarSource {
    AppliedEnv
}
