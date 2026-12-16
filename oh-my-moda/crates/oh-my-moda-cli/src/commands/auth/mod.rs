pub(crate) mod login;
pub(crate) mod logout;
pub(crate) mod status;

/// `ommd auth login|logout|status`（REQ-064，與 Claude Code `auth` 行為對齊）。
#[derive(Debug, clap::Subcommand)]
pub(crate) enum AuthCommands {
    /// 登入：啟動登入流程，將憑證安全儲存於使用者層級設定。
    Login {
        /// 預先填入登入頁的電子郵件地址（--email）。
        #[arg(long)]
        email: Option<String>,
        /// 以 SSO 流程登入（--sso）。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        sso: bool,
        /// 以 API 用量計費（Anthropic Console 類）憑證登入；未指定則使用訂閱模式（--console）。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        console: bool,
    },
    /// 登出：清除已儲存的憑證；重複執行為冪等（已登出時回報已是登出狀態，不報錯）。
    Logout,
    /// 顯示認證狀態（預設 JSON；--text 輸出純文字；不發出網路請求）。
    Status {
        /// 輸出 JSON（預設）。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        json: bool,
        /// 輸出純文字（--text）。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        text: bool,
    },
}

pub(crate) async fn run(cmd: AuthCommands) {
    match cmd {
        AuthCommands::Login { email, sso, console } => {
            login::run(email.as_deref(), sso, console)
        }
        AuthCommands::Logout => logout::run(),
        AuthCommands::Status { json: _, text } => status::run(text),
    }
}
