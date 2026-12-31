pub(crate) mod args;
pub(crate) mod chatgpt;
pub(crate) mod login;
pub(crate) mod logout;
pub(crate) mod status;

pub(crate) use args::AuthCommands;

/// `ommd auth login|logout|status`（REQ-221 第一階段 M0-M2：moda API key 為預設登入方式）。
pub(crate) async fn run(cmd: AuthCommands) {
    match cmd {
        AuthCommands::Login {
            provider,
            method,
            email,
            sso,
            console,
        } => {
            login::run(
                provider.as_deref(),
                method.as_deref(),
                email.as_deref(),
                sso,
                console,
            )
            .await
        }
        AuthCommands::Logout { provider } => logout::run(provider.as_deref()).await,
        AuthCommands::Status { json, text } => status::run(json, text),
    }
}
