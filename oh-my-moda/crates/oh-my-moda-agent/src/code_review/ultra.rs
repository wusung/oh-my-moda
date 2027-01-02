//! `ommd ultrareview`／`/code-review ultra` 本機多代理審查（REQ-060；lead 裁決 OQ-3）。
//!
//! 沿用 REQ-276 引擎：[`level::ultra_plan`] 的 4 個審查代理並行，之後 1 個驗證代理；
//! findings 不截斷、Nit／Pre-existing 全顯示（FR-060-11）。成功的審查代理 < 2 時
//! 回錯、不給不完整結果（FR-060-12）；總逾時涵蓋全部代理（FR-060-08）。
//! 不呼叫任何雲端審查服務；CLI 只做參數解析與輸出（NFR-060-02）。

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use oh_my_moda_model::Model;
use serde_json::{json, Value};

use super::engine;
use super::format::{self, finding_text};
use super::git::ReviewEnv;
use super::level::{ultra_plan, Reviewer};
use super::target::{self, PrRef, Target, TargetError};
use super::ReviewFinding;

/// `--timeout` 預設分鐘數（對標 `claude ultrareview`）。
pub const DEFAULT_TIMEOUT_MINUTES: u64 = 45;

/// 審查代理成功數下限（FR-060-12）。
pub const MIN_SUCCESSFUL_REVIEWERS: usize = 2;

/// 失敗的審查代理。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedAgent {
    pub agent: String,
    pub error: String,
}

/// 一次完成的 ultrareview。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UltraReport {
    /// 範圍說明（輸出標頭）。
    pub description: String,
    /// target 為 PR／MR 時填入（`--post` 用）。
    pub pr: Option<PrRef>,
    pub reviewers: Vec<Reviewer>,
    pub findings: Vec<ReviewFinding>,
    pub failed: Vec<FailedAgent>,
    /// 全部模型呼叫的累計 token 數（input＋output；端點未回報時為 0）。
    pub tokens: u64,
}

/// ultrareview 錯誤；都應非零結束。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UltraError {
    Target(String),
    /// 成功的審查代理不足 [`MIN_SUCCESSFUL_REVIEWERS`]。
    TooFewReviewers { ok: usize, failed: Vec<FailedAgent> },
    Timeout(Duration),
    Post(String),
}

impl std::fmt::Display for UltraError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UltraError::Target(m) | UltraError::Post(m) => f.write_str(m),
            UltraError::TooFewReviewers { ok, failed } => {
                write!(f, "ultrareview failed: only {ok} of {} review agents succeeded (need at least {MIN_SUCCESSFUL_REVIEWERS}); no findings printed", ok + failed.len())?;
                for a in failed {
                    write!(f, "\n  - {}: {}", a.agent, a.error)?;
                }
                Ok(())
            }
            UltraError::Timeout(d) => write!(
                f,
                "ultrareview timed out after {} minute(s); all review agents were stopped and no findings were printed",
                d.as_secs().div_ceil(60)
            ),
        }
    }
}

impl std::error::Error for UltraError {}

impl From<TargetError> for UltraError {
    fn from(e: TargetError) -> Self {
        UltraError::Target(e.to_string())
    }
}

/// target 原文 → [`Target`]（FR-060-04）：純數字（可加 `#`）為 PR；其他為基礎分支；未給為預設分支。
pub fn resolve_target(env: &ReviewEnv, raw: Option<&str>) -> Result<Target, UltraError> {
    let raw = raw.map(str::trim).unwrap_or("");
    if raw.is_empty() {
        return Ok(Target::DefaultBranch);
    }
    if is_pr_number(raw) {
        return Ok(target::classify(env, Some(raw))?);
    }
    if !env.rev_exists(raw) {
        return Err(UltraError::Target(format!(
            "base branch not found: `{raw}` (expected a PR number or an existing base branch)"
        )));
    }
    Ok(Target::Range { range: format!("{raw}...HEAD"), uncommitted: false })
}

/// target 是否為 PR 編號（`--post` 只對 PR 有效，FR-060-07）。
pub fn is_pr_number(raw: &str) -> bool {
    let n = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
}

/// 規範遵循代理用的規則：CLAUDE.md 注入內容（`claude_md`）＋repo 根目錄的 AGENTS.md、REVIEW.md。
pub fn with_repo_rules(env: &ReviewEnv, claude_md: Option<&str>) -> Option<String> {
    let root = env
        .git(&["rev-parse", "--show-toplevel"])
        .map(|s| std::path::PathBuf::from(s.trim()))
        .unwrap_or_else(|_| env.repo.clone());
    let mut parts: Vec<String> = Vec::new();
    parts.extend(claude_md.map(str::to_string));
    // `--restricted` 不自動讀 repo 的規則檔（SA-050）。
    let names: &[&str] = if oh_my_moda_config::restricted::active() { &[] } else { &["AGENTS.md", "REVIEW.md"] };
    for name in names {
        if let Ok(text) = std::fs::read_to_string(root.join(name)) {
            parts.push(format!("Contents of {name}:\n{text}"));
        }
    }
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

/// 以目前目錄與 `home` 載入規則（CLI 用）。
pub fn load_rules(env: &ReviewEnv, home: &Path) -> Option<String> {
    let claude_md = crate::claude_md::load_injection(&env.repo, home).block;
    with_repo_rules(env, claude_md.as_deref())
}

/// 取 diff、跑 4＋1 代理；`timeout` 涵蓋全部代理。
pub async fn run(
    model: Arc<dyn Model>,
    env: &ReviewEnv,
    raw_target: Option<&str>,
    rules: Option<&str>,
    timeout: Duration,
) -> Result<UltraReport, UltraError> {
    let target = resolve_target(env, raw_target)?;
    let diff = target::collect(env, &target)?;
    let plan = ultra_plan();
    let mut report = UltraReport {
        description: diff.description.clone(),
        pr: diff.pr.clone(),
        reviewers: plan.reviewers.clone(),
        findings: Vec::new(),
        failed: Vec::new(),
        tokens: 0,
    };
    if diff.diff.trim().is_empty() {
        return Ok(report);
    }
    let work = async {
        let (outcomes, tokens) = engine::run_reviewers(&model, &plan, &diff.diff, rules, None).await;
        report.tokens += tokens;
        let mut all = Vec::new();
        let mut ok = 0;
        for (reviewer, result) in outcomes {
            match result {
                Ok(f) => {
                    ok += 1;
                    all.extend(f);
                }
                Err(error) => report.failed.push(FailedAgent { agent: reviewer.name().to_string(), error }),
            }
        }
        if ok < MIN_SUCCESSFUL_REVIEWERS {
            return Err(UltraError::TooFewReviewers { ok, failed: report.failed.clone() });
        }
        let findings = engine::dedup(all);
        if findings.is_empty() {
            return Ok(findings);
        }
        let (kept, tokens) = engine::verify_findings(&model, &diff.diff, findings, None).await;
        report.tokens += tokens;
        Ok(kept)
    };
    let findings = tokio::time::timeout(timeout, work).await.map_err(|_| UltraError::Timeout(timeout))??;
    report.findings = format::select(findings, true, true, None).findings;
    Ok(report)
}

fn failed_note(report: &UltraReport) -> String {
    if report.failed.is_empty() {
        return String::new();
    }
    let mut out = format!(
        "\n\nNote: {} of {} review agents failed; findings come from the remaining agents:",
        report.failed.len(),
        report.reviewers.len()
    );
    for a in &report.failed {
        out.push_str(&format!("\n  - {}: {}", a.agent, a.error));
    }
    out
}

/// 文字輸出（FR-060-05：格式同 REQ-276；無問題為 `Code review found no issues.`）。
pub fn render_text(report: &UltraReport) -> String {
    let header = format!(
        "Ultrareview ({} review agents + 1 verification agent) of {}:",
        report.reviewers.len(),
        report.description
    );
    let shown = format::Shown { findings: report.findings.clone(), hidden_minor: 0, truncated: 0 };
    let mut out = format::render(&header, &shown);
    out.push_str(&failed_note(report));
    out
}

fn finding_json(f: &ReviewFinding) -> Value {
    json!({
        "file": f.finding.file,
        "line": f.finding.line,
        "summary": f.finding.message,
        "suggestion": f.suggestion,
        "tags": f.tags.iter().map(|t| t.label()).collect::<Vec<_>>(),
    })
}

/// `--json` 輸出（FR-060-06）：findings 欄位同 REQ-276 審查代理的 findings 結構。
pub fn to_json(report: &UltraReport) -> Value {
    json!({
        "target": report.description,
        "review_agents": report.reviewers.iter().map(|r| r.name()).collect::<Vec<_>>(),
        "verification_agents": 1,
        "failed_agents": report.failed.iter().map(|a| json!({"agent": a.agent, "error": a.error})).collect::<Vec<_>>(),
        "findings": report.findings.iter().map(finding_json).collect::<Vec<_>>(),
    })
}

/// `--post` 的留言內文：全部 findings。
pub fn post_body(report: &UltraReport) -> String {
    let mut body = String::from("**ommd ultrareview**\n\n");
    if report.findings.is_empty() {
        body.push_str(format::NO_ISSUES);
    }
    for (i, f) in report.findings.iter().enumerate() {
        let (head, fix) = finding_text(f);
        body.push_str(&format!("{}. {head}\n   {fix}\n", i + 1));
    }
    body.push_str(&failed_note(report));
    body
}

/// `--post`（FR-060-07）：以一則一般留言發到 PR（`gh pr comment`／`glab mr note`）。
pub fn post(env: &ReviewEnv, pr: &PrRef, body: &str) -> Result<(), UltraError> {
    let (program, args) = match pr.host {
        target::Host::GitHub => ("gh", ["pr", "comment", pr.id.as_str(), "--body", body]),
        target::Host::GitLab => ("glab", ["mr", "note", pr.id.as_str(), "--message", body]),
    };
    let out = env.run(program, &args).map_err(|e| UltraError::Post(format!("--post: {e}")))?;
    if !out.ok {
        return Err(UltraError::Post(format!("--post: `{program} {} {}` failed: {}", args[0], args[1], out.stderr)));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
