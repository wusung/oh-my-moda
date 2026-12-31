//! `--comment`：把 findings 發成 PR inline comment（GitHub `gh`）或 MR note
//! （GitLab `glab mr note`）（REQ-276 FR-276-08、NFR-276-03）。
//!
//! 重試不重複發布：已發布的 finding 鍵記在 `<git-dir>/ommd-code-review-posted`，
//! 發布內文另附 `<!-- ommd-code-review:<key> -->` 標記。

use std::collections::HashSet;
use std::io::Write;

use super::format::finding_text;
use super::git::ReviewEnv;
use super::target::{remote_host, Host, PrRef, Target};
use super::ReviewFinding;

const LEDGER: &str = "ommd-code-review-posted";

/// 發布結果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommentReport {
    pub posted: usize,
    pub skipped_duplicates: usize,
    /// 發布失敗的 finding 與原因。
    pub failed: Vec<(ReviewFinding, String)>,
}

/// 穩定的 finding 鍵（FNV-1a 64，跨版本一致）。
pub fn finding_key(f: &ReviewFinding) -> String {
    let src = format!("{}\n{:?}\n{}", f.finding.file, f.finding.line, f.finding.message);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in src.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn pr_number(id: &str) -> &str {
    let tail = id.trim_end_matches('/');
    tail.rsplit('/').next().unwrap_or(tail)
}

/// GitHub API 路徑前綴：URL 帶 owner/repo 時用之，否則交給 `gh api` 的 `{owner}/{repo}` 佔位。
fn github_repo_path(id: &str) -> String {
    if let Some(rest) = id.split("github.com/").nth(1) {
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() >= 4 && parts[2] == "pull" {
            return format!("repos/{}/{}", parts[0], parts[1]);
        }
    }
    "repos/{owner}/{repo}".to_string()
}

fn run_ok(env: &ReviewEnv, program: &str, args: &[&str]) -> Result<String, String> {
    let out = env.run(program, args)?;
    if out.ok {
        Ok(out.stdout)
    } else {
        Err(format!("`{program} {}` failed: {}", args.first().copied().unwrap_or(""), out.stderr))
    }
}

/// 非 PR target 時找對應的 PR／MR；找不到即報錯（不得靜默略過）。
pub fn resolve_pr(env: &ReviewEnv, target: &Target, from_diff: Option<&PrRef>) -> Result<PrRef, String> {
    if let Some(pr) = from_diff {
        return Ok(pr.clone());
    }
    let host = remote_host(env);
    let branch = match target {
        Target::Branch(b) => Some(b.as_str()),
        _ => None,
    };
    let found = match host {
        Host::GitHub => {
            let mut args = vec!["pr", "view"];
            args.extend(branch);
            args.extend(["--json", "number", "--jq", ".number"]);
            run_ok(env, "gh", &args).map(|s| s.trim().to_string())
        }
        Host::GitLab => {
            let mut args = vec!["mr", "view"];
            args.extend(branch);
            args.extend(["-F", "json"]);
            run_ok(env, "glab", &args).and_then(|s| {
                let v: serde_json::Value = serde_json::from_str(&s).map_err(|e| e.to_string())?;
                v.get("iid").and_then(|n| n.as_u64()).map(|n| n.to_string()).ok_or_else(|| "no iid".into())
            })
        }
    };
    match found {
        Ok(id) if !id.is_empty() => Ok(PrRef { host, id }),
        Ok(_) | Err(_) => Err(
            "--comment: no pull request / merge request found for this target; nothing was posted".to_string(),
        ),
    }
}

fn load_ledger(env: &ReviewEnv) -> HashSet<String> {
    env.git_dir()
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join(LEDGER)).ok())
        .map(|s| s.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

fn append_ledger(env: &ReviewEnv, entry: &str) {
    if let Ok(dir) = env.git_dir() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(LEDGER)) {
            let _ = writeln!(f, "{entry}");
        }
    }
}

fn post_one(env: &ReviewEnv, pr: &PrRef, head_sha: &str, f: &ReviewFinding, body: &str) -> Result<(), String> {
    match (pr.host, f.finding.line) {
        (Host::GitHub, Some(line)) => {
            let api = format!("{}/pulls/{}/comments", github_repo_path(&pr.id), pr_number(&pr.id));
            let (b, c, p, l) = (
                format!("body={body}"),
                format!("commit_id={head_sha}"),
                format!("path={}", f.finding.file),
                format!("line={line}"),
            );
            let args = ["api", "--method", "POST", &api, "-f", &b, "-f", &c, "-f", &p, "-F", &l, "-f", "side=RIGHT"];
            run_ok(env, "gh", &args).map(|_| ())
        }
        (Host::GitHub, None) => run_ok(env, "gh", &["pr", "comment", &pr.id, "--body", body]).map(|_| ()),
        (Host::GitLab, _) => run_ok(env, "glab", &["mr", "note", &pr.id, "-m", body]).map(|_| ()),
    }
}

/// 對每個 finding 各發一則；已發布者略過。單筆失敗記下後繼續。
pub fn post(env: &ReviewEnv, pr: &PrRef, findings: &[ReviewFinding]) -> Result<CommentReport, String> {
    let head_sha = match pr.host {
        Host::GitHub => run_ok(env, "gh", &["pr", "view", &pr.id, "--json", "headRefOid", "--jq", ".headRefOid"])?
            .trim()
            .to_string(),
        Host::GitLab => String::new(),
    };
    let ledger = load_ledger(env);
    let mut report = CommentReport::default();
    for f in findings {
        let key = finding_key(f);
        let entry = format!("{:?}:{}:{key}", pr.host, pr.id);
        if ledger.contains(&entry) {
            report.skipped_duplicates += 1;
            continue;
        }
        let (head, fix) = finding_text(f);
        let body = format!("{head}\n\n{fix}\n\n<!-- ommd-code-review:{key} -->");
        if let Err(why) = post_one(env, pr, &head_sha, f, &body) {
            report.failed.push((f.clone(), why));
            continue;
        }
        append_ledger(env, &entry);
        report.posted += 1;
    }
    Ok(report)
}
