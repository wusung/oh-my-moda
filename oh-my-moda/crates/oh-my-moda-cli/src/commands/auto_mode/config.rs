use oh_my_moda_config::settings::Settings;

/// `ommd auto-mode config` 引數。
#[derive(Debug, clap::Args)]
pub(crate) struct ConfigArgs {}

/// 印出目前生效的 auto mode 設定 JSON。
///
/// 各來源的規則串接後展開 `$defaults`；沒有規則的類別用內建規則（REQ-067 FR-067-09）。
/// 輸出僅含 JSON，可供管線處理（`| jq`）。
pub(crate) fn run(_args: ConfigArgs) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(&Settings::load()?.auto_mode.effective())?;
    println!("{json}");
    Ok(())
}
