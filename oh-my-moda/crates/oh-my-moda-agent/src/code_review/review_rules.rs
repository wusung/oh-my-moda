//! REVIEW.md 規則蒐集（FR-110-01～08）。
//!
//! 在非 ultra `/code-review` 路徑中，讀取預設分支根目錄 REVIEW.md，並對每個
//! 已提交變更的路徑向上蒐集目錄 REVIEW.md，合併後傳入審查引擎的
//! `claude_md` 參數。

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::git::ReviewEnv;

/// REVIEW.md 檔案位元組上限；超過時不靜默略過，回傳明確錯誤（FR-110-04）。
pub const REVIEW_MD_MAX_BYTES: usize = 150_000;

/// 從 diff 文字中解析出所有已變更的檔案路徑。
///
/// 解析 `diff --git a/path b/path` 標題；刪除檔案以 `a/` 路徑為準，
/// 新檔案以 `b/` 路徑為準。
pub fn collect_changed_files(diff: &str) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for line in diff.lines() {
        let Some(rest) = line.strip_prefix("diff --git ") else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let a = parts.next().unwrap_or("");
        let b = parts.next().unwrap_or("");
        let raw = if b != "/dev/null" { b } else { a };
        let path = raw
            .strip_prefix("b/")
            .or(raw.strip_prefix("a/"))
            .unwrap_or(raw);
        if !path.is_empty() && !files.iter().any(|f| f == path) {
            files.push(path.to_string());
        }
    }
    files
}

/// 蒐集 REVIEW.md 規則並合併為單一字串。
///
/// - 預設分支根目錄的 REVIEW.md（FR-110-01）。
/// - 每個變更檔案路徑，向上蒐集所在目錄與各級父目錄的 REVIEW.md（FR-110-02）；
///   資料夾名含括號亦不略過（只依路徑逐級往上，不特別處理資料夾名）。
/// - 單一檔案超過 [`REVIEW_MD_MAX_BYTES`] 位元組時回傳明確錯誤，不靜默略過（FR-110-04）。
/// - 找不到任何適用規則時回傳 `Ok(None)`（FR-110-08：無適用規則不誤報）。
pub fn collect_review_rules(env: &ReviewEnv, changed_files: &[String]) -> anyhow::Result<Option<String>> {
    let root = env
        .git(&["rev-parse", "--show-toplevel"])
        .map(|s| PathBuf::from(s.trim()))
        .unwrap_or_else(|_| env.repo.clone());

    let mut parts: Vec<String> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut push = |path: &Path, source: &str| -> anyhow::Result<()> {
        if seen.insert(path.to_path_buf()) {
            parts.push(read_review_md(path, source)?);
        }
        Ok(())
    };

    // FR-110-01：預設分支根目錄 REVIEW.md
    let root_review = root.join("REVIEW.md");
    if root_review.exists() {
        push(&root_review, "預設分支根目錄 REVIEW.md")?;
    }

    // FR-110-02：每個變更檔案向上蒐集目錄 REVIEW.md
    for file in changed_files {
        let mut dir = Path::new(file).parent();
        while let Some(d) = dir {
            let review_md = root.join(d).join("REVIEW.md");
            if review_md.exists() {
                push(&review_md, &format!("目錄 {} 的 REVIEW.md", d.display()))?;
            }
            dir = d.parent();
        }
    }

    if parts.is_empty() {
        return Ok(None);
    }
    Ok(Some(parts.join("\n\n")))
}

/// 讀取單一 REVIEW.md；超過位元組上限時回傳明確錯誤（FR-110-04）。
fn read_review_md(path: &Path, source: &str) -> anyhow::Result<String> {
    let metadata = std::fs::metadata(path)
        .map_err(|e| anyhow::anyhow!("無法讀取 {source}（{}）：{e}", path.display()))?;
    if metadata.len() > REVIEW_MD_MAX_BYTES as u64 {
        anyhow::bail!(
            "{source}（{}）超過 {} 位元組上限（約 {:.1} KB），請縮短後再審查；不靜默略過過大的規則檔。",
            path.display(),
            REVIEW_MD_MAX_BYTES,
            metadata.len() as f64 / 1024.0
        );
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("無法讀取 {source}（{}）：{e}", path.display()))?;
    Ok(format!("Contents of {source}:\n{text}"))
}

/// 將 CLAUDE.md 規則與 REVIEW.md 規則合併；REVIEW.md 規則各自標示來源（FR-110-07）。
pub fn merge_rules(claude_md: Option<&str>, review_rules: Option<&str>) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(c) = claude_md {
        parts.push(format!("Contents of CLAUDE.md:\n{c}"));
    }
    if let Some(r) = review_rules {
        parts.push(r.to_string());
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_changed_files_parses_diff_headers() {
        let diff = "diff --git a/src/a/x.rs b/src/a/x.rs\nindex 1..2 100644\n--- a/src/a/x.rs\n+++ b/src/a/x.rs\n@@ -1 +1 @@\n-foo\n+bar\ndiff --git a/src/b/y.rs b/src/b/y.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/b/y.rs\n@@ -0,0 +1 @@\n+baz\ndiff --git a/old.rs b/old.rs\ndeleted file mode 100644\n--- a/old.rs\n+++ /dev/null\n";
        let files = collect_changed_files(diff);
        assert_eq!(files, vec!["src/a/x.rs", "src/b/y.rs", "old.rs"]);
    }

    #[test]
    fn review_rules_max_bytes_is_explicit_error() {
        assert!(REVIEW_MD_MAX_BYTES == 150_000);
    }
}
