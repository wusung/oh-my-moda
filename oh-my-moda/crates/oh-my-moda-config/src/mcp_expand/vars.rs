//! 變數來源（FR-299-03）。

/// 展開時查詢變數的介面。空字串算已設定。
pub trait VarSource {
    fn get(&self, name: &str) -> Option<String>;

    /// `get` 沒有值、也沒有 `:-default` 時的補值；只有政策的規則端使用（REQ-115 FR-115-12）。
    fn fallback(&self, _name: &str) -> Option<String> {
        None
    }
}

/// ommd 的啟動環境。ommd 不會把設定檔的 `env` 寫進自己的行程環境。
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LaunchEnv;

impl VarSource for LaunchEnv {
    fn get(&self, name: &str) -> Option<String> {
        std::env::var(name).ok()
    }
}

/// 伺服器設定值的變數來源，所有展開都由此取得。
///
/// 目前只有啟動環境。D-145 在這裡加入使用者層、`--settings`、managed 層的 `env`；
/// 專案層與 local 層的 `env` 永遠不得加入（FR-299-03）。
pub fn server_vars() -> impl VarSource {
    LaunchEnv
}
