//! 審查範圍含未提交改動後的提示，以及 `--comment` 哪些 finding 可以發布（D-441、REQ-276 FR-276-03、08）。

use std::collections::{HashMap, HashSet};

use super::git::ReviewEnv;
use super::target::{self, PrRef};
use super::{comment, engine, ReviewFinding};

/// 沒有任何已追蹤改動時送給審查代理的內容（不含未追蹤檔）。
pub(super) const NO_TRACKED_CHANGES: &str = "(There are no tracked changes compared with the base branch.)\n";
/// 沒有改動且沒有 finding 時的輸出。
pub(super) const NOTHING_TO_REVIEW: &str = "沒有可審查的改動";

/// 只有未追蹤檔時的提示；沒有未追蹤檔時為 `None`。
pub(super) fn untracked_note(env: &ReviewEnv) -> Option<String> {
    let list = env.git(&["ls-files", "--others", "--exclude-standard", "-z", "--", ":/"]).ok()?;
    let count = list.split('\0').filter(|f| !f.is_empty()).count();
    (count > 0).then(|| format!("有 {count} 個未追蹤檔，未納入，可先 `git add`。"))
}

/// diff 超過上限時，列出沒有審到（含只審到一部分）的檔案。
pub(super) fn truncation_note(diff: &str) -> Option<String> {
    let files = engine::unreviewed_files(diff);
    (!files.is_empty()).then(|| format!("diff 超過上限，以下檔案沒有審完：{}", files.join("、")))
}

/// PR diff 新版側出現的行號（新增與脈絡行），依檔案。
fn diff_lines(diff: &str) -> HashMap<&str, HashSet<usize>> {
    let mut files: HashMap<&str, HashSet<usize>> = HashMap::new();
    // 目前檔案、下一個新版行號、hunk 內剩下的舊版與新版行數
    let (mut file, mut next, mut old, mut new) = (None, 0, 0usize, 0usize);
    for line in diff.lines() {
        if old == 0 && new == 0 {
            if let Some(name) = line.strip_prefix("+++ ") {
                file = name.strip_prefix("b/");
                if let Some(name) = file {
                    files.entry(name).or_default();
                }
            } else if let Some(hunk) = line.strip_prefix("@@ -") {
                let mut sides = hunk.split(' ').map(|side| {
                    let mut parts = side.trim_start_matches('+').split(',').map(|n| n.parse().unwrap_or(0));
                    (parts.next().unwrap_or(0), parts.next().unwrap_or(1))
                });
                old = sides.next().map_or(0, |s| s.1);
                (next, new) = sides.next().unwrap_or((0, 0));
            }
            continue;
        }
        if line.starts_with('-') {
            old = old.saturating_sub(1);
        } else if !line.starts_with('\\') {
            if !line.starts_with('+') {
                old = old.saturating_sub(1);
            }
            if let Some(lines) = file.and_then(|f| files.get_mut(f)) {
                lines.insert(next);
            }
            (next, new) = (next + 1, new.saturating_sub(1));
        }
    }
    files
}

/// 分成可發布與不發布（附原因）。無法確認時一則都不發布。
fn split(env: &ReviewEnv, pr: &PrRef, findings: &[ReviewFinding]) -> (Vec<ReviewFinding>, Vec<(ReviewFinding, String)>) {
    let none = |why: String| (Vec::new(), findings.iter().map(|f| (f.clone(), why.clone())).collect());
    let dirty = match env.git(&["diff", "--name-only", "--no-renames", "--no-ext-diff", "--no-textconv", "-z", "HEAD"]) {
        Ok(list) => list,
        Err(e) => return none(format!("無法確認未提交改動：{e}")),
    };
    let dirty: HashSet<&str> = dirty.split('\0').collect();
    let diff = match target::read_pr(env, pr) {
        Ok(diff) => diff,
        Err(e) => return none(format!("取不到 PR diff：{e}")),
    };
    let lines = diff_lines(&diff);
    let (mut publishable, mut withheld) = (Vec::new(), Vec::new());
    for f in findings {
        let file = f.finding.file.trim_start_matches("./");
        let in_diff = lines.get(file).is_some_and(|l| f.finding.line.is_none_or(|n| l.contains(&n)));
        match (dirty.contains(file), in_diff) {
            (true, _) => withheld.push((f.clone(), "該檔有未提交改動".to_string())),
            (false, false) => withheld.push((f.clone(), "不在 PR diff 內".to_string())),
            (false, true) => publishable.push(f.clone()),
        }
    }
    (publishable, withheld)
}

fn place(f: &ReviewFinding) -> String {
    f.finding.line.map_or_else(|| f.finding.file.clone(), |line| format!("{}:{line}", f.finding.file))
}

/// 發布可發布的 finding，回傳附加在輸出尾端的結果說明。
pub(super) fn publish(env: &ReviewEnv, pr: &PrRef, findings: &[ReviewFinding]) -> Result<String, String> {
    let (publishable, withheld) = if findings.is_empty() { (Vec::new(), Vec::new()) } else { split(env, pr, findings) };
    let report = comment::post(env, pr, &publishable)?;
    let mut out = format!("--comment: posted {} comment(s) to {}", report.posted, pr.id);
    if report.skipped_duplicates > 0 {
        out.push_str(&format!(" ({} already posted, skipped)", report.skipped_duplicates));
    }
    out.push('.');
    if !withheld.is_empty() {
        out.push_str(&format!("\n未發布 {} 則：", withheld.len()));
        for (f, why) in &withheld {
            out.push_str(&format!("\n- {} — {}（{why}）", place(f), f.finding.message));
        }
    }
    if !report.failed.is_empty() {
        out.push_str(&format!("\n發布失敗 {} 則：", report.failed.len()));
        for (f, why) in &report.failed {
            out.push_str(&format!("\n- {} — {why}", place(f)));
        }
    }
    Ok(out)
}
