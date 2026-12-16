use crate::args::Args;
use crate::commands::auto_mode::effective;
use oh_my_moda_config::settings::{default_auto_mode_settings, AutoModeSettings, Settings};
use oh_my_moda_model::anthropic::AnthropicModel;
use oh_my_moda_model::Model;

/// `ommd auto-mode critique` 引數。
#[derive(Debug, clap::Args)]
pub(crate) struct CritiqueArgs {
    /// 指定用於評估的模型；未指定時使用目前 session 的主模型。
    #[arg(long)]
    pub model: Option<String>,
}

/// 對使用者自訂的 auto mode 規則取得 AI 回饋。
///
/// 僅 `critique` 子命令會發起模型 API 請求（NFR-067-01）。
pub(crate) async fn run(args: CritiqueArgs, cli_args: &Args) -> anyhow::Result<()> {
    let defaults = default_auto_mode_settings();
    let settings = Settings::load()?;
    let user_rules = &settings.auto_mode;

    // 有效規則：使用者設定覆寫預設。
    let effective = effective(user_rules, &defaults);

    // 判定使用者是否有自訂規則（全部四類皆為預設且使用者未設定 = 無自訂）。
    let has_custom = user_rules.environment.is_some()
        || user_rules.allow.is_some()
        || user_rules.soft_deny.is_some()
        || user_rules.hard_deny.is_some();

    if !has_custom {
        println!("使用者設定檔中未設定 autoMode 規則，無需評估。");
        return Ok(());
    }

    // 解析模型：--model 優先，否則使用設定的主模型。
    let model_name = args
        .model
        .clone()
        .unwrap_or_else(|| settings.model_name());
    let endpoint = settings.model_endpoint_or_default();
    let api_key = settings.model_api_key();

    let model = AnthropicModel::new(endpoint, api_key, model_name.clone());

    // 建構評估提示詞。
    let prompt = build_critique_prompt(&effective);

    let generation = model.generate(&prompt, None).await?;
    println!("{}", generation.text);
    Ok(())
}

fn build_critique_prompt(rules: &AutoModeSettings) -> String {
    let mut s = String::new();
    s.push_str("請評估以下 auto mode 權限規則設定，並提供改進建議：\n\n");
    s.push_str("```json\n");
    s.push_str(&serde_json::to_string_pretty(rules).unwrap_or_default());
    s.push_str("\n```\n\n");
    s.push_str("規則分為四類：environment、allow、soft_deny、hard_deny。\n");
    s.push_str("請從安全性、誤判風險、與操作性角度給出具體改進建議。");
    s
}
