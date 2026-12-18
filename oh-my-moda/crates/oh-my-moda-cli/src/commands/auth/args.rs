use crate::*;

/// `ommd auth login|logout|status`（REQ-221 第一階段 M0-M2）。
#[derive(Debug, clap::Subcommand)]
pub(crate) enum AuthCommands {
    /// 登入：將 API 金鑰寫入憑證庫（moda 為預設 provider；第一階段僅支援 api-key）。
    Login {
        /// Provider id（預設 moda）。
        #[arg(long)]
        provider: Option<String>,
        /// 登入方式：api-key | oauth | device（第一階段僅 api-key）。
        #[arg(long)]
        method: Option<String>,
        /// 預填登入頁的電子郵件（REQ-064 FR-064-02；第一階段儲存於憑證 account 欄位）。
        #[arg(long)]
        email: Option<String>,
        /// 以 SSO 流程登入（REQ-064 FR-064-02；第一階段與 api-key 並存接受，端點流程於 M3-M6 實作）。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        sso: bool,
        /// 以 API 用量計費模式登入（REQ-064 FR-064-03；第一階段與 api-key 並存接受）。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        console: bool,
    },
    /// 登出：未給 --provider 刪除全部憑證；給了只刪該 provider；冪等。
    Logout {
        /// Provider id；未給則刪除全部。
        #[arg(long)]
        provider: Option<String>,
    },
    /// 顯示登入狀態（預設 JSON；--text 輸出可讀文字）。
    Status {
        /// 輸出 JSON。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        json: bool,
        /// 輸出可讀文字（等同 --json 的 pretty 顯示）。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        text: bool,
    },
}
