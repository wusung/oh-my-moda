//! `/code-review`（別名 `/review`）指令本體（REQ-276）。
//!
//! 只由使用者輸入的斜線命令觸發（FR-276-13）：本指令不註冊為模型可呼叫的 tool。
//! 斜線命令經 [`super::background`] 在背景執行 [`run`]；錯誤（未知旗標、PR 讀取失敗）以 `Err` 回傳。
//! `/code-review ultra [target]` 交給本機多代理審查（REQ-060／REQ-276 FR-276-12，[`super::ultra`]）。

use std::path::Path;
use std::sync::{Arc, Mutex};

use oh_my_moda_model::Model;

use super::args::{self, ReviewArgs};
use super::git::ReviewEnv;
use super::session::SessionState;
use super::target::{self, Target};
use super::{comment, engine, fix, format, review_rules, scope, ultra};

/// `/code-review ultra` 不支援的旗標訊息（`--post` 請改用 `ommd ultrareview <PR> --post`）。
pub const ULTRA_FLAGS_UNSUPPORTED: &str =
    "`/code-review ultra` does not take --comment, --fix, --include-* or --max-findings (all findings are shown); use `ommd ultrareview <PR> --post` to post findings to a PR";

/// 一次執行的外部依賴。
pub struct Context<'a> {
    pub model: Arc<dyn Model>,
    pub env: ReviewEnv,
    pub state: &'a Mutex<SessionState>,
    /// 給審查 subagent 的 CLAUDE.md 規則。
    pub claude_md: Option<String>,
}

/// 給審查 subagent 的 CLAUDE.md 規則。
pub fn load_claude_md(env: &ReviewEnv) -> Option<String> {
    let home = dirs::home_dir().unwrap_or_else(|| env.repo.clone());
    crate::claude_md::load_injection(&env.repo, Path::new(&home)).block
}

/// 不執行審查，只檢查參數；背景執行前先用它立即回報錯誤旗標。
pub fn validate(tokens: &[&str]) -> anyhow::Result<ReviewArgs> {
    let args = args::parse(tokens).map_err(|e| anyhow::anyhow!("{e}"))?;
    let extra = args.comment || args.fix || args.include_nits || args.include_pre_existing || args.max_findings.is_some();
    if args.ultra && extra {
        anyhow::bail!("{ULTRA_FLAGS_UNSUPPORTED}");
    }
    Ok(args)
}

/// 執行指令（`tokens` 不含命令名）。回傳審查輸出與全部模型呼叫的累計 token 數（input＋output）。
pub async fn run(ctx: &Context<'_>, tokens: &[&str]) -> anyhow::Result<(String, u64)> {
    let args = validate(tokens)?;
    if args.ultra {
        return run_ultra(ctx, &args).await;
    }
    let resolved = ctx.state.lock().expect("code-review session lock").resolve(&args);
    let target = target::classify(&ctx.env, args.target.as_deref()).map_err(|e| anyhow::anyhow!("{e}"))?;
    let diff = target::collect_for_review(&ctx.env, &target).map_err(|e| anyhow::anyhow!("{e}"))?;
    let rules = review_rules::collect(&ctx.env, &diff.diff);
    let review_md = rules.prompt();
    // 無 target 且沒有已追蹤改動：照樣送審查請求（REQ-276 FR-276-03）。
    let nothing = matches!(target, Target::DefaultBranch) && diff.diff.trim().is_empty();
    let (mut findings, total_tokens) = engine::run_review(
        ctx.model.clone(),
        &resolved.plan,
        if nothing { scope::NO_TRACKED_CHANGES } else { &diff.diff },
        ctx.claude_md.as_deref(),
        review_md.as_deref(),
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    if let Some(path) = &diff.path_filter {
        findings.retain(|f| target::in_path(&f.finding.file, path));
    }
    let shown = format::select(findings, resolved.show_nits, resolved.show_pre_existing, resolved.max_findings);
    let header = format!("Code review ({} effort) of {}:", resolved.level.as_str(), diff.description);
    let mut out = format::render(&header, &shown);
    if nothing && shown.findings.is_empty() {
        out = scope::NOTHING_TO_REVIEW.to_string();
    }
    let notes = [nothing.then(|| scope::untracked_note(&ctx.env)).flatten(), scope::truncation_note(&diff.diff)];
    for note in notes.into_iter().flatten() {
        out.push_str(&format!("\n\n{note}"));
    }
    if let Some(summary) = rules.summary() {
        out.push_str(&format!("\n\n{summary}"));
    }
    finish(ctx, &args, &target, &diff, &shown.findings, &mut out).await?;
    Ok((out, total_tokens))
}

/// `/code-review ultra [target]`：本機 4＋1 代理審查（REQ-060），target 語意同 `ommd ultrareview`。
async fn run_ultra(ctx: &Context<'_>, args: &ReviewArgs) -> anyhow::Result<(String, u64)> {
    let timeout = std::time::Duration::from_secs(ultra::DEFAULT_TIMEOUT_MINUTES * 60);
    let rules = ultra::with_repo_rules(&ctx.env, ctx.claude_md.as_deref());
    let report = ultra::run(ctx.model.clone(), &ctx.env, args.target.as_deref(), rules.as_deref(), timeout)
        .await
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok((ultra::render_text(&report), report.tokens))
}

/// `--comment`／`--fix` 後續動作；結果附加在輸出尾端。
async fn finish(
    ctx: &Context<'_>,
    args: &ReviewArgs,
    target: &Target,
    diff: &target::ReviewDiff,
    findings: &[super::ReviewFinding],
    out: &mut String,
) -> anyhow::Result<()> {
    if args.comment {
        match comment::resolve_pr(&ctx.env, target, diff.pr.as_ref()) {
            Ok(pr) => {
                let report = scope::publish(&ctx.env, &pr, findings).map_err(|e| anyhow::anyhow!("{out}\n\n--comment: {e}"))?;
                out.push_str(&format!("\n\n{report}"));
            }
            Err(_) => out.push_str("\n\n--comment 已忽略：這個 target 沒有對應的 PR／MR。"),
        }
    }
    if args.fix {
        match fix::apply(ctx.model.clone(), &ctx.env, &diff.diff, findings).await {
            Ok(msg) => out.push_str(&format!("\n\n{msg}")),
            Err(e) => anyhow::bail!("{out}\n\n{e}"),
        }
    }
    Ok(())
}
