use crate::commands::auto_mode::filter_by_label;
use oh_my_moda_config::settings::default_auto_mode_settings;

/// `ommd auto-mode defaults` 引數。
#[derive(Debug, clap::Args)]
pub(crate) struct DefaultArgs {
    /// 僅顯示 label 以該前綴開頭（不分大小寫）的規則。
    #[arg(long)]
    pub label: Option<String>,
}

/// 印出內建預設的 auto mode 規則 JSON。
///
/// `--label <prefix>` 僅保留 label 以該前綴開頭（case-insensitive）的規則。
pub(crate) fn run(args: DefaultArgs) -> anyhow::Result<()> {
    let defaults = default_auto_mode_settings();
    let filtered = match &args.label {
        Some(prefix) => filter_by_label(&defaults, prefix),
        None => defaults,
    };
    let json = serde_json::to_string_pretty(&filtered)?;
    println!("{json}");
    Ok(())
}
