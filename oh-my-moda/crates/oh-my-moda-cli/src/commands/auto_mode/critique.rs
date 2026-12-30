use crate::args::Args;
use oh_my_moda_config::auto_mode::CustomRules;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::Model;
use std::sync::Arc;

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
    let settings = Settings::load()?;
    let custom = settings.auto_mode.custom_rules();

    if custom.is_empty() {
        println!("沒有自訂的 autoMode 規則，無需評估。");
        return Ok(());
    }

    // 解析模型：--model 優先，否則使用設定的主模型。
    let model_name = args
        .model
        .clone()
        .unwrap_or_else(|| settings.model_name());
    crate::setup::endpoint_trust::exit_if_blocked(&settings);

    // D-048：critique 回覆較長、推理模型的 thinking 也佔預算，預設上限提高為
    // CRITIQUE_MAX_TOKENS（--max-tokens／OMMD_MAX_TOKENS 仍優先）；截斷或空回覆回錯誤（非 0 結束）。
    // D-060 Redo：固定預設，不讀 CLAUDE_CODE_MAX_OUTPUT_TOKENS、不套用模型清單（rc.11 行為）。
    let model = oh_my_moda_agent::model_access::model_for(&settings, &model_name, |name| {
        Arc::new(oh_my_moda_agent::model_access::anthropic(&settings, name).with_default_max_tokens(CRITIQUE_MAX_TOKENS))
    });

    // 建構評估提示詞。
    let prompt = build_critique_prompt(&custom);

    let generation = model.generate(&prompt, None).await?;
    if generation.text.trim().is_empty() {
        anyhow::bail!("model returned an empty response");
    }
    println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&generation.text));
    Ok(())
}

/// critique 未指定 `--max-tokens` 時的輸出上限（D-048）。
const CRITIQUE_MAX_TOKENS: u32 = 16384;

/// 逐類別列出自訂規則、內建規則與兩者的關係（FR-067-11）。
fn build_critique_prompt(rules: &[CustomRules]) -> String {
    let categories: Vec<serde_json::Value> = rules
        .iter()
        .map(|r| {
            let relation = if r.keeps_builtin { "加入內建規則" } else { "取代內建規則" };
            serde_json::json!({
                "category": r.category,
                "relation": relation,
                "custom": r.custom,
                "builtin": r.builtin,
            })
        })
        .collect();
    let mut s = String::new();
    s.push_str("請評估以下 auto mode 權限規則設定，並提供改進建議：\n\n");
    s.push_str("```json\n");
    s.push_str(&serde_json::to_string_pretty(&categories).unwrap_or_default());
    s.push_str("\n```\n\n");
    s.push_str("規則分為四類：environment、allow、soft_deny、hard_deny；只列出有自訂規則的類別。\n");
    s.push_str("custom 是自訂規則，builtin 是內建規則，relation 說明兩者的關係。\n");
    s.push_str("請從安全性、誤判風險、與操作性角度給出具體改進建議。");
    s
}
