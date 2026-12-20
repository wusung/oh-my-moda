pub(crate) mod config;
pub(crate) mod critique;
pub(crate) mod defaults;
pub(crate) mod reset;

use crate::args::Args;

/// `ommd auto-mode` 子命令群組：檢視、評估與重置 auto mode 規則設定。
#[derive(Debug, clap::Subcommand)]
pub(crate) enum AutoModeCommands {
    /// 印出目前生效的 auto mode 設定（使用者值覆寫內建預設）。
    Config(config::ConfigArgs),
    /// 印出內建預設的 auto mode 規則 JSON（可用 --label 過濾）。
    Defaults(defaults::DefaultArgs),
    /// 對使用者自訂的 auto mode 規則取得 AI 回饋。
    Critique(critique::CritiqueArgs),
    /// 從使用者設定檔移除 autoMode 區段，重置為預設。
    Reset(reset::ResetArgs),
}

/// 使用者設定覆寫內建預設，未設定的類別以預設填充。
pub(crate) fn effective(
    user: &oh_my_moda_config::settings::AutoModeSettings,
    defaults: &oh_my_moda_config::settings::AutoModeSettings,
) -> oh_my_moda_config::settings::AutoModeSettings {
    oh_my_moda_config::settings::AutoModeSettings {
        environment: user.environment.clone().or(defaults.environment.clone()),
        allow: user.allow.clone().or(defaults.allow.clone()),
        soft_deny: user.soft_deny.clone().or(defaults.soft_deny.clone()),
        hard_deny: user.hard_deny.clone().or(defaults.hard_deny.clone()),
    }
}

/// 依 `--label` 過濾所有類別中的規則：規則字串包含該字串（不分大小寫）即保留。
///
/// D-044 起規則是 Claude Code 格式的自然語言字串，沒有獨立 label 欄位，改對規則字串做子字串比對
/// （舊格式規則的字串以 label 開頭，原本的前綴比對結果仍包含在內）。
pub(crate) fn filter_by_label(
    settings: &oh_my_moda_config::settings::AutoModeSettings,
    needle: &str,
) -> oh_my_moda_config::settings::AutoModeSettings {
    let n = needle.to_lowercase();
    settings.map_categories(|rules| {
        rules
            .iter()
            .filter(|r| r.as_text().to_lowercase().contains(&n))
            .cloned()
            .collect()
    })
}

/// `ommd auto-mode` 子命令群組的分發入口。
pub(crate) async fn run(cmd: AutoModeCommands, cli_args: Args) {
    let result = match cmd {
        AutoModeCommands::Config(a) => config::run(a),
        AutoModeCommands::Defaults(a) => defaults::run(a),
        AutoModeCommands::Critique(a) => critique::run(a, &cli_args).await,
        AutoModeCommands::Reset(a) => reset::run(a),
    };
    if let Err(e) = result {
        eprintln!("ommd auto-mode: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests;
