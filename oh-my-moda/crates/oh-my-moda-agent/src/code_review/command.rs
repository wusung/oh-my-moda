//! `/code-review`（別名 `/review`）指令本體（REQ-276）。
//!
//! 只由使用者輸入的斜線命令觸發（FR-276-13）：本指令不註冊為模型可呼叫的 tool。
//! 錯誤（未知旗標、PR 讀取失敗、`ultra`）以 `Err` 回傳，指令非零結束。

use std::path::Path;
use std::sync::{Arc, Mutex};

use oh_my_moda_model::Model;

use super::args::{self, ReviewArgs};
use super::git::ReviewEnv;
use super::session::{self, SessionState};
use super::target::{self, Target};
use super::{comment, engine, fix, format};

/// `/code-review ultra` 的訊息（FR-276-12；REQ-060 未實作）。
pub const CLOUD_UNSUPPORTED: &str =
    "雲端審查未支援（REQ-060）：`/code-review ultra` 需要雲端審查，ommd 尚未實作；未執行本機審查。";

/// 一次執行的外部依賴。
pub struct Context<'a> {
    pub model: Arc<dyn Model>,
    pub env: ReviewEnv,
    pub state: &'a Mutex<SessionState>,
    /// 給審查 subagent 的 CLAUDE.md 規則。
    pub claude_md: Option<String>,
}

/// 斜線命令入口：`parts[0]` 為 `/code-review` 或 `/review`。
pub async fn handle(parts: &[&str], model: Arc<dyn Model>) -> anyhow::Result<Option<String>> {
    let env = ReviewEnv::from_cwd();
    let home = dirs::home_dir().unwrap_or_else(|| env.repo.clone());
    let claude_md = crate::claude_md::load_injection(&env.repo, Path::new(&home)).block;
    let ctx = Context { model, env, state: session::global(), claude_md };
    run(&ctx, parts.get(1..).unwrap_or(&[])).await.map(Some)
}

/// 執行指令（`tokens` 不含命令名）。
pub async fn run(ctx: &Context<'_>, tokens: &[&str]) -> anyhow::Result<String> {
    let args = args::parse(tokens).map_err(|e| anyhow::anyhow!("{e}"))?;
    if args.ultra {
        anyhow::bail!("{CLOUD_UNSUPPORTED}");
    }
    let resolved = ctx.state.lock().expect("code-review session lock").resolve(&args);
    let target = target::classify(&ctx.env, args.target.as_deref()).map_err(|e| anyhow::anyhow!("{e}"))?;
    let diff = target::collect(&ctx.env, &target).map_err(|e| anyhow::anyhow!("{e}"))?;
    let mut findings = engine::run_review(ctx.model.clone(), &resolved.plan, &diff.diff, ctx.claude_md.as_deref())
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    if let Some(path) = &diff.path_filter {
        findings.retain(|f| target::in_path(&f.finding.file, path));
    }
    let shown = format::select(findings, resolved.show_nits, resolved.show_pre_existing, resolved.max_findings);
    let header = format!("Code review ({} effort) of {}:", resolved.level.as_str(), diff.description);
    let mut out = format::render(&header, &shown);
    finish(ctx, &args, &target, &diff, &shown.findings, &mut out).await?;
    Ok(out)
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
        let pr = comment::resolve_pr(&ctx.env, target, diff.pr.as_ref()).map_err(|e| anyhow::anyhow!("{out}\n\n{e}"))?;
        let report = comment::post(&ctx.env, &pr, findings).map_err(|e| anyhow::anyhow!("{out}\n\n--comment: {e}"))?;
        out.push_str(&format!(
            "\n\n--comment: posted {} comment(s) to {}{}.",
            report.posted,
            pr.id,
            if report.skipped_duplicates > 0 {
                format!(" ({} already posted, skipped)", report.skipped_duplicates)
            } else {
                String::new()
            }
        ));
    }
    if args.fix {
        match fix::apply(ctx.model.clone(), &ctx.env, &diff.diff, findings).await {
            Ok(msg) => out.push_str(&format!("\n\n{msg}")),
            Err(e) => anyhow::bail!("{out}\n\n{e}"),
        }
    }
    Ok(())
}
