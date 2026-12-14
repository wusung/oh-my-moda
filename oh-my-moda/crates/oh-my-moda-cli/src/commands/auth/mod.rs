pub(crate) mod login;
pub(crate) mod logout;
pub(crate) mod status;

use crate::args::AuthCommands;

pub(crate) async fn run(cmd: AuthCommands) {
    match cmd {
        AuthCommands::Login { provider, method } => login::run(provider.as_deref(), method.as_deref()),
        AuthCommands::Logout { provider } => logout::run(provider.as_deref()),
        AuthCommands::Status { json: _, text } => status::run(text),
    }
}
