use crate::commands::auto_mode::effective;
use oh_my_moda_config::settings::{default_auto_mode_settings, AutoModeSettings, Settings};

/// `ommd auto-mode config` 引數。
#[derive(Debug, clap::Args)]
pub(crate) struct ConfigArgs {}

/// 印出目前生效的 auto mode 設定 JSON。
///
/// 使用者設定有覆寫的類別以使用者值為準，未設定的類別以內建預設填充。
/// 輸出僅含 JSON，可供管線處理（`| jq`）。
pub(crate) fn run(_args: ConfigArgs) -> anyhow::Result<()> {
    let defaults = default_auto_mode_settings();
    let user = Settings::load()?.auto_mode;
    let effective_settings = effective(&user, &defaults);
    let json = serde_json::to_string_pretty(&effective_settings)?;
    println!("{json}");
    Ok(())
}
