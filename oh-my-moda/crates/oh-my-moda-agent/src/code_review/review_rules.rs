//! `/code-review` 的 REVIEW.md 規則檔（REQ-110）。
//!
//! - 根目錄 REVIEW.md 只讀預設分支上的版本（FR-110-01），變更本身不能改寫審查它的規則。
//! - 資料夾 REVIEW.md 讀工作樹，沿每個變更檔的路徑向上蒐集（FR-110-02），以路徑元件逐級比對，不經 glob（FR-110-03）。
//! - 過大者截斷並標示；讀取失敗或超出總量者逐項列出原因，不中止審查（FR-110-04／05、NFR-110-02）。

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use oh_my_moda_config::debug;

use super::git::ReviewEnv;
use super::target;

pub const REVIEW_MD: &str = "REVIEW.md";
/// 單一 REVIEW.md 的上限；超過即截斷並標示（FR-110-04）。
pub const MAX_FILE_BYTES: usize = 150_000;
/// 全部 REVIEW.md 合計上限；超過者逐項列為未套用（FR-110-05）。
pub const MAX_TOTAL_BYTES: usize = 400_000;
/// 輸出中最多列出的「不適用」規則檔數（debug log 不受限）。
const MAX_LISTED: usize = 10;

/// 規則檔的處理結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Applied,
    Truncated,
    Skipped(String),
}

/// 一個適用於本次變更的規則檔。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleFile {
    /// 相對 repo 根目錄的路徑。
    pub path: String,
    /// 來源說明（root／folder；FR-110-07）。
    pub source: String,
    pub bytes: usize,
    /// 適用的變更檔案數。
    pub files: usize,
    pub status: Status,
    text: String,
}

/// 本次審查的規則檔集合。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReviewRules {
    pub files: Vec<RuleFile>,
    /// repo 內存在、但不適用於本次變更的規則檔（FR-110-06）。
    pub not_applicable: Vec<String>,
}

impl ReviewRules {
    /// 給審查 subagent 的規則內容；沒有可套用的規則時為 `None`。
    pub fn prompt(&self) -> Option<String> {
        let parts: Vec<String> = self
            .files
            .iter()
            .filter(|f| !matches!(f.status, Status::Skipped(_)))
            .map(|f| {
                let scope = match f.path.strip_suffix(REVIEW_MD) {
                    Some("") | None => "all changed files".to_string(),
                    Some(dir) => format!("only files under {dir}"),
                };
                let note = match f.status {
                    Status::Truncated => format!("\n[{} truncated after {MAX_FILE_BYTES} bytes]", f.path),
                    _ => String::new(),
                };
                format!("Contents of {} ({}; applies to {scope}):\n{}{note}", f.path, f.source, f.text)
            })
            .collect();
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }

    /// 附在審查輸出尾端的說明；repo 沒有 REVIEW.md 時為 `None`（NFR-110-04）。
    pub fn summary(&self) -> Option<String> {
        if self.files.is_empty() && self.not_applicable.is_empty() {
            return None;
        }
        let mut lines = Vec::new();
        if self.files.is_empty() {
            lines.push("No applicable REVIEW.md for this change.".to_string());
        } else {
            lines.push("REVIEW.md rules:".to_string());
        }
        for f in &self.files {
            let state = match &f.status {
                Status::Applied => "applied".to_string(),
                Status::Truncated => {
                    format!("partially applied: {} bytes, truncated after {MAX_FILE_BYTES} bytes", f.bytes)
                }
                Status::Skipped(why) => format!("not applied: {why}"),
            };
            lines.push(format!("- {} ({}) — {state}", f.path, f.source));
        }
        if !self.not_applicable.is_empty() {
            let shown = self.not_applicable.iter().take(MAX_LISTED).cloned().collect::<Vec<_>>().join(", ");
            let more = match self.not_applicable.len().saturating_sub(MAX_LISTED) {
                0 => String::new(),
                n => format!(" (+{n} more)"),
            };
            lines.push(format!("Not applicable to this change: {shown}{more}"));
        }
        Some(lines.join("\n"))
    }

    /// 記錄每個規則檔的路徑、大小、適用檔案數與是否套用（NFR-110-03、AC-110-06）。
    fn log(&self) {
        for f in &self.files {
            debug::log(
                "code-review",
                format!("{} source={} bytes={} files={} status={:?}", f.path, f.source, f.bytes, f.files, f.status),
            );
        }
        for path in &self.not_applicable {
            debug::log("code-review", format!("{path} files=0 status=NotApplicable"));
        }
        if self.files.is_empty() {
            debug::log("code-review", "no applicable REVIEW.md".to_string());
        }
    }
}

/// 蒐集適用於 `diff` 的規則檔。
pub fn collect(env: &ReviewEnv, diff: &str) -> ReviewRules {
    let changed = changed_files(diff);
    let mut rules = ReviewRules::default();
    // `--restricted` 不自動讀 REVIEW.md（SA-050）。
    if changed.is_empty() || oh_my_moda_config::restricted::active() {
        return rules;
    }
    let root = env.git(&["rev-parse", "--show-toplevel"]).map(|s| PathBuf::from(s.trim_end())).unwrap_or_else(|_| env.repo.clone());
    let mut budget = MAX_TOTAL_BYTES;
    if let Some((source, content)) = root_rules(env) {
        rules.files.push(rule_file(REVIEW_MD.to_string(), source, changed.len(), content, &mut budget));
    }
    for (dir, files) in folders_above(&changed) {
        let rel = format!("{dir}/{REVIEW_MD}");
        let path = root.join(&rel);
        if path.symlink_metadata().is_err() {
            continue;
        }
        let content = std::fs::read(&path)
            .map_err(|e| format!("cannot read: {e}"))
            .and_then(|b| String::from_utf8(b).map_err(|_| "cannot read: not valid UTF-8".to_string()));
        rules.files.push(rule_file(rel, "folder".to_string(), files, content, &mut budget));
    }
    rules.not_applicable = tracked_review_md(env)
        .into_iter()
        .filter(|p| !rules.files.iter().any(|f| f.path == *p))
        .map(|p| if p == REVIEW_MD { format!("{p} (not on the default branch)") } else { p })
        .collect();
    rules.log();
    rules
}

/// 預設分支上的根目錄 REVIEW.md；不存在或無法判定預設分支時為 `None`。
fn root_rules(env: &ReviewEnv) -> Option<(String, Result<String, String>)> {
    let base = target::default_base(env).ok()?;
    let spec = format!("{base}:{REVIEW_MD}");
    if !env.run("git", &["cat-file", "-e", &spec]).is_ok_and(|o| o.ok) {
        return None;
    }
    Some((format!("root, default branch {base}"), env.git(&["show", &spec])))
}

fn rule_file(path: String, source: String, files: usize, content: Result<String, String>, budget: &mut usize) -> RuleFile {
    let mut out = RuleFile { path, source, bytes: 0, files, status: Status::Applied, text: String::new() };
    let mut text = match content {
        Ok(t) => t,
        Err(why) => {
            out.status = Status::Skipped(why);
            return out;
        }
    };
    out.bytes = text.len();
    if text.len() > MAX_FILE_BYTES {
        let end = (0..=MAX_FILE_BYTES).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(0);
        text.truncate(end);
        out.status = Status::Truncated;
    }
    if text.len() > *budget {
        out.status = Status::Skipped(format!("REVIEW.md files exceed {MAX_TOTAL_BYTES} bytes in total"));
        return out;
    }
    *budget -= text.len();
    out.text = text;
    out
}

/// 變更檔案的所有上層資料夾（不含根目錄）→ 其下的變更檔案數。
fn folders_above(changed: &[String]) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for file in changed {
        let path = Path::new(file);
        // PR diff 來自遠端：含 `..` 或絕對路徑者不得帶出 repo。
        if !path.components().all(|c| matches!(c, Component::Normal(_))) {
            continue;
        }
        for dir in path.ancestors().skip(1).filter_map(Path::to_str).filter(|d| !d.is_empty()) {
            *out.entry(dir.to_string()).or_insert(0) += 1;
        }
    }
    out
}

/// 已追蹤的全部 REVIEW.md（相對 repo 根目錄）。
fn tracked_review_md(env: &ReviewEnv) -> Vec<String> {
    env.git(&["ls-files", "-z", "--full-name", "--", ":(top,glob)**/REVIEW.md"])
        .map(|s| s.split('\0').filter(|p| !p.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}

/// 從 diff 標頭取出變更檔案（重新命名取新路徑）；支援含空白與 git 引號跳脫的路徑。
pub fn changed_files(diff: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in diff.lines() {
        let path = if let Some(rest) = line.strip_prefix("diff --git ") {
            same_path(rest)
        } else {
            line.strip_prefix("rename to ").or_else(|| line.strip_prefix("copy to ")).map(unquote)
        };
        out.extend(path);
    }
    out.sort();
    out.dedup();
    out
}

/// `a/P b/P` → `P`；兩側不同（重新命名）時為 `None`，由 `rename to` 行提供。
fn same_path(rest: &str) -> Option<String> {
    let mid = rest.len() / 2;
    let (left, right) = (rest.get(..mid)?, rest.get(mid..)?.strip_prefix(' ')?);
    let (left, right) = (unquote(left), unquote(right));
    if left == right {
        return Some(left); // diff.noprefix
    }
    let (left, right) = (left.split_once('/')?.1, right.split_once('/')?.1);
    (left == right).then(|| left.to_string())
}

/// 還原 git 的 C 風格引號路徑（`"\346\226\207"`）；未加引號者原樣回傳。
fn unquote(raw: &str) -> String {
    let Some(inner) = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
        return raw.to_string();
    };
    let mut out = Vec::new();
    let mut bytes = inner.bytes().peekable();
    while let Some(b) = bytes.next() {
        if b != b'\\' {
            out.push(b);
            continue;
        }
        match bytes.next() {
            Some(d @ b'0'..=b'7') => {
                let mut value = u32::from(d - b'0');
                for _ in 0..2 {
                    if let Some(d) = bytes.next_if(|d| (b'0'..=b'7').contains(d)) {
                        value = value * 8 + u32::from(d - b'0');
                    }
                }
                out.push(value as u8);
            }
            Some(b't') => out.push(b'\t'),
            Some(b'n') => out.push(b'\n'),
            Some(b'r') => out.push(b'\r'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests;
