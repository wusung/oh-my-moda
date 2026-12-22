//! `ommd code-review` / `/code-review` — REVIEW.md 規則檔支援（REQ-110）。
//!
//! 探索 repository 預設分支上的根目錄 `REVIEW.md`，以及已提交變更檔案
//! 向上至 repository root 的所有資料夾 `REVIEW.md`（FR-110-01／02），將
//! 規則套用到本機程式碼審查，並輸出 findings 與偵錯日誌（NFR-110-03）。
//!
//! 不存取網路（NFR-110-01）；單一規則檔的讀取失敗不中止審查
//! （NFR-110-02）。路徑僅用 Path 操作，不經 glob/escape，因此含
//! 方括號與圓括號的資料夾不受影響（FR-110-03）。
//!
//! 輸出中永不印出「REVIEW.md wasn't followed」這類誤導訊息（FR-110-06；
//! 無適用規則檔時明確回報「無適用規則檔”，FR-110-05／08）。

use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// REVIEW.md 檔名。
pub const REVIEW_MD: &str = "REVIEW.md";
/// 150,000 bytes 上限（FR-110-04 / NFR-110-02：超過不得靜默略過）。
pub const MAX_REVIEW_BYTES: u64 = 150_000;

/// REVIEW.md 的規則來源（FR-110-07：輸出必須標示採用的來源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewSource {
    /// Repository 根目錄，從預設分支讀取。
    Root,
    /// 變更檔案上層資料夾，從工作樹讀取。
    Folder,
}

/// 單一 REVIEW.md 的偵錯紀錄（NFR-110-03：可從日誌重建每個規則檔的
/// 路徑、大小、適用檔案數與是否套用）。
#[derive(Debug, Clone)]
pub struct ReviewDebugEntry {
    /// 相對於 repository root 的路徑。
    pub path: PathBuf,
    pub source: ReviewSource,
    pub size: u64,
    pub truncated: bool,
    pub skip_reason: Option<String>,
    /// 適用的變更檔案相對路徑。
    pub applies_to: Vec<String>,
    pub applied: bool,
}

impl ReviewDebugEntry {
    fn line(&self) -> String {
        let applied = if self.applied { "已套用" } else { "未套用" };
        let source = match self.source {
            ReviewSource::Root => "預設分支根目錄",
            ReviewSource::Folder => "資料夾層級",
        };
        let mut line = format!(
            "{} | {} | {} bytes | 適用於 {} 個檔案 | {}",
            self.path.display(),
            source,
            self.size,
            self.applies_to.len(),
            applied
        );
        if let Some(reason) = &self.skip_reason {
            line.push_str(&format!(" | 跳過原因：{reason}"));
        }
        line
    }
}

/// 已準備好的規則檔：偵測到的規則。
struct PreparedReview {
    entry: ReviewDebugEntry,
    rules: Vec<String>,
}

/// 單一審查發現。
#[derive(Debug, Clone)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub message: String,
    pub review_path: PathBuf,
}

/// 執行 `/code-review`，回傳完整報告文字（供 CLI 或斜線指令輸出）。
pub fn run_code_review(target_dir: Option<&Path>) -> String {
    let mut out = String::new();
    writeln!(&mut out, "ommd code-review — REVIEW.md 規則檔審查（REQ-110）").unwrap();
    writeln!(&mut out).unwrap();

    let cwd = target_dir
        .and_then(|p| p.canonicalize().ok())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let Some(root) = git_repo_root(&cwd) else {
        writeln!(&mut out, "錯誤：不在 git repository 中，無法執行 /code-review。").unwrap();
        return out;
    };
    writeln!(&mut out, "Repository：{}", root.display()).unwrap();

    let default_branch = git_default_branch(&root);
    writeln!(&mut out, "預設分支：{default_branch}").unwrap();

    let changed = changed_files(&root, &default_branch);
    writeln!(&mut out, "已提交變更檔案：{}", changed.len()).unwrap();
    for f in &changed {
        let _ = writeln!(&mut out, "  {f}");
    }
    writeln!(&mut out).unwrap();

    let mut prepared: Vec<PreparedReview> = Vec::new();
    let mut findings: Vec<Finding> = Vec::new();

    // 1. 根目錄 REVIEW.md：從預設分支讀取（FR-110-01），適用於全部變更檔案。
    if let Some(bytes) = read_review_from_branch(&root, &default_branch) {
        let applies_to = changed.clone();
        if let Some(pr) = prepare_review(
            PathBuf::from(REVIEW_MD),
            ReviewSource::Root,
            &bytes,
            &applies_to,
        ) {
            findings.extend(check_findings(&pr, &root));
            prepared.push(pr);
        }
    }

    // 2. 資料夾層級 REVIEW.md：沿變更檔案路徑向上蒐集（FR-110-02）。
    collect_folder_reviews(&root, &changed, &mut prepared, &mut findings);

    // 3. 套用的規則檔輸出（FR-110-07：標示來源與路徑）。
    render_reviews_section(&mut out, &prepared);

    // 4. 審查發現。
    render_findings_section(&mut out, &findings);

    // 5. 偵錯日誌（NFR-110-03）。
    render_debug_section(&mut out, &prepared);

    // 6. 無適用規則檔時的明確回報（FR-110-05／08，避免「wasn't followed"）。
    render_footer(&mut out, &prepared, &changed);

    out
}

/// 來源標籤（用於輸出；FR-110-07 要求標示來源）。
fn source_label(entry: &ReviewDebugEntry) -> &'static str {
    match entry.source {
        ReviewSource::Root => "root",
        ReviewSource::Folder => "folder",
    }
}

/// 將原始位元組準備成可供審查的規則檔（FR-110-04：超過上限截斷並標示）。
fn prepare_review(
    path: PathBuf,
    source: ReviewSource,
    bytes: &[u8],
    applies_to: &[String],
) -> Option<PreparedReview> {
    let (content, size, truncated, skip_reason) = prepare_content(bytes);
    let rules = detect_rules(&content);
    let applied = !truncated && !content.trim().is_empty();
    Some(PreparedReview {
        entry: ReviewDebugEntry {
            path,
            source,
            size,
            truncated,
            skip_reason,
            applies_to: applies_to.to_vec(),
            applied,
        },
        rules,
    })
}

/// 掃描變更檔案上層資料夾的 REVIEW.md（FR-110-02）；讀取失敗不中止審查（NFR-110-02）。
fn collect_folder_reviews(
    root: &Path,
    changed: &[String],
    prepared: &mut Vec<PreparedReview>,
    findings: &mut Vec<Finding>,
) {
    for dir in folder_candidates(changed) {
        match read_review_from_fs(root, &dir) {
            Ok(Some(bytes)) => {
                let applies_to: Vec<String> = changed
                    .iter()
                    .filter(|f| is_under(f, &dir))
                    .cloned()
                    .collect();
                if let Some(pr) =
                    prepare_review(dir.join(REVIEW_MD), ReviewSource::Folder, &bytes, &applies_to)
                {
                    findings.extend(check_findings(&pr, root));
                    prepared.push(pr);
                }
            }
            Ok(None) => {} // 檔案不存在：正常，不列入日誌
            Err(e) => {
                prepared.push(PreparedReview {
                    entry: ReviewDebugEntry {
                        path: dir.join(REVIEW_MD),
                        source: ReviewSource::Folder,
                        size: 0,
                        truncated: false,
                        skip_reason: Some(e),
                        applies_to: changed
                            .iter()
                            .filter(|f| is_under(f, &dir))
                            .cloned()
                            .collect(),
                        applied: false,
                    },
                    rules: Vec::new(),
                });
            }
        }
    }
}

/// 套用的規則檔段落。
fn render_reviews_section(out: &mut String, prepared: &[PreparedReview]) {
    writeln!(out, "=== 套用的 REVIEW.md 規則檔 ===").unwrap();
    let mut any_applied = false;
    for pr in prepared {
        if pr.entry.applied {
            any_applied = true;
            let _ = writeln!(
                out,
                "[{}] {} —— {} bytes —— 適用於 {} 個檔案 —— 已套用",
                source_label(&pr.entry),
                pr.entry.path.display(),
                pr.entry.size,
                pr.entry.applies_to.len()
            );
            for rule in &pr.rules {
                let _ = writeln!(out, "  偵測到的規則：{rule}");
            }
        }
    }
    if !any_applied {
        writeln!(out, "(無已套用的規則檔)").unwrap();
    }
    writeln!(out).unwrap();
}

/// 審查發現段落。
fn render_findings_section(out: &mut String, findings: &[Finding]) {
    writeln!(out, "=== 審查發現 ===").unwrap();
    if findings.is_empty() {
        writeln!(out, "(無發現)").unwrap();
    } else {
        for f in findings {
            let _ = writeln!(out, "- {}:{}: {}", f.file, f.line, f.message);
        }
    }
    writeln!(out).unwrap();
}

/// 偵錯日誌段落（NFR-110-03）。
fn render_debug_section(out: &mut String, prepared: &[PreparedReview]) {
    writeln!(out, "=== 偵錯日誌（NFR-110-03）===").unwrap();
    for pr in prepared {
        let _ = writeln!(out, "{}", pr.entry.line());
    }
    writeln!(out).unwrap();
}

/// 無適用規則檔時的明確回報段落（FR-110-05／08）。
fn render_footer(out: &mut String, prepared: &[PreparedReview], changed: &[String]) {
    if prepared.is_empty() {
        writeln!(out, "無適用規則檔（no applicable REVIEW.md）。").unwrap();
    } else if changed.is_empty() {
        writeln!(out, "本次無變更檔案；無適用規則檔。").unwrap();
    } else if prepared.iter().all(|pr| pr.entry.applies_to.is_empty()) {
        writeln!(
            out,
            "本次變更未觸及任何含 REVIEW.md 的資料夾；上述規則檔不適用於本次變更（無適用規則檔）。"
        )
        .unwrap();
    }
}

/// 檢查單一規則檔對其適用檔案的規則違反（FR-110-01／02）。
fn check_findings(prepared: &PreparedReview, root: &Path) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    if !prepared.entry.applied || prepared.entry.truncated {
        return findings;
    }
    for rule in &prepared.rules {
        for file in &prepared.entry.applies_to {
            let Ok(text) = std::fs::read_to_string(root.join(file)) else { continue };
            if rule == "禁止新增 TODO" {
                for (i, line) in text.lines().enumerate() {
                    if line.to_ascii_lowercase().contains("todo") {
                        findings.push(Finding {
                            file: file.clone(),
                            line: i + 1,
                            message: format!(
                                "違反「禁止新增 TODO」：行內出現「TODO」（來源：{}）",
                                prepared.entry.path.display()
                            ),
                            review_path: prepared.entry.path.clone(),
                        });
                    }
                }
            } else if rule == "函式需有 doc comment" && file.ends_with(".go") {
                let lines: Vec<&str> = text.lines().collect();
                for (i, line) in lines.iter().enumerate() {
                    if is_func_decl(line) && !previous_line_is_comment(&lines, i) {
                        findings.push(Finding {
                            file: file.clone(),
                            line: i + 1,
                            message: format!(
                                "違反「函式需有 doc comment」：函式 `{}` 缺少 doc comment（來源：{}）",
                                func_name(line),
                                prepared.entry.path.display()
                            ),
                            review_path: prepared.entry.path.clone(),
                        });
                    }
                }
            }
        }
    }
    findings
}

fn is_func_decl(line: &str) -> bool {
    line.trim_start().starts_with("func ")
}

fn previous_line_is_comment(lines: &[&str], i: usize) -> bool {
    let mut j = i;
    while j > 0 {
        j -= 1;
        let trimmed = lines[j].trim_start();
        if trimmed.is_empty() {
            continue;
        }
        return trimmed.starts_with("//")
            || trimmed.starts_with("/*")
            || trimmed.starts_with("*")
            || trimmed.starts_with("*/");
    }
    false
}

fn func_name(line: &str) -> String {
    let rest = line.trim_start().strip_prefix("func ").unwrap_or(line.trim_start());
    rest.split(|c: char| c == '(' || c.is_whitespace())
        .next()
        .unwrap_or("")
        .trim_end_matches('*')
        .trim()
        .to_string()
}

/// 偵測規則檔內容所表達的規則（目前支援兩種可測試規則；擴充時在此新增）。
fn detect_rules(content: &str) -> Vec<String> {
    let mut rules: Vec<String> = Vec::new();
    let lower = content.to_ascii_lowercase();
    let has_todo = lower.contains("todo");
    let has_prohibit = content.contains("禁止")
        || content.contains("不得")
        || lower.contains("no todo")
        || lower.contains("must not")
        || lower.contains("never");
    if has_todo && has_prohibit {
        rules.push("禁止新增 TODO".to_string());
    }
    if lower.contains("doc comment") || content.contains("函式需有 doc comment") {
        rules.push("函式需有 doc comment".to_string());
    }
    rules
}

/// 將位元組轉為內容字串；超過上限則截斷並標示（FR-110-04 / NFR-110-02）。
fn prepare_content(bytes: &[u8]) -> (String, u64, bool, Option<String>) {
    let size = bytes.len() as u64;
    if size > MAX_REVIEW_BYTES {
        let content = String::from_utf8_lossy(&bytes[..MAX_REVIEW_BYTES as usize]).to_string();
        let reason = format!(
            "檔案大小 {size} bytes 超過 {MAX_REVIEW_BYTES} bytes 上限，已截斷；未完整遵守該規則"
        );
        (content, size, true, Some(reason))
    } else {
        (String::from_utf8_lossy(bytes).to_string(), size, false, None)
    }
}

/// git repository 根目錄。
fn git_repo_root(cwd: &Path) -> Option<PathBuf> {
    Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(cwd)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()))
}

/// 解析預設分支（remote origin/HEAD；否則目前分支；否則 "main"）。
fn git_default_branch(root: &Path) -> String {
    if let Ok(out) = Command::new("git")
        .args(["symbolic-ref", "--short", "refs/remotes/origin/HEAD"])
        .current_dir(root)
        .output()
    {
        if out.status.success() {
            let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if let Some(name) = name.strip_prefix("origin/") {
                if !name.is_empty() {
                    return name.to_string();
                }
            }
            if !name.is_empty() {
                return name;
            }
        }
    }
    if let Ok(out) = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(root)
        .output()
    {
        if out.status.success() {
            let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !name.is_empty() && name != "HEAD" {
                return name;
            }
        }
    }
    "main".to_string()
}

/// 已提交變更檔案清單（預設分支 .. HEAD；無分支時退回工作樹 vs HEAD）。
fn changed_files(root: &Path, base: &str) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    let spec = format!("{base}..HEAD");
    if let Ok(out) = Command::new("git")
        .args(["diff", "--name-only", &spec])
        .current_dir(root)
        .output()
    {
        if out.status.success() {
            files = parse_names(&out.stdout);
        }
    }
    if files.is_empty() {
        // 退回：工作樹 vs HEAD 的變更（未分支直接在預設分支工作的情境）。
        if let Ok(out) = Command::new("git")
            .args(["diff", "--name-only", "HEAD"])
            .current_dir(root)
            .output()
        {
            if out.status.success() {
                let more = parse_names(&out.stdout);
                if !more.is_empty() {
                    files = more;
                }
            }
        }
    }
    files.sort_unstable();
    files.dedup();
    files
}

fn parse_names(stdout: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// 變更檔案上層資料夾清單（向上至 root，不含 root 本身；Path 操作不碰 glob）。
fn folder_candidates(changed: &[String]) -> Vec<PathBuf> {
    let mut dirs = BTreeSet::new();
    for f in changed {
        let mut cur = Path::new(f);
        while let Some(parent) = cur.parent() {
            if parent.as_os_str().is_empty() {
                break;
            }
            dirs.insert(parent.to_path_buf());
            cur = parent;
        }
    }
    dirs.into_iter().collect()
}

/// 路徑是否位於資料夾之下。
fn is_under(file: &str, dir: &Path) -> bool {
    Path::new(file).starts_with(dir)
}

/// 從預設分支讀取根目錄 REVIEW.md（FR-110-01）。
fn read_review_from_branch(root: &Path, branch: &str) -> Option<Vec<u8>> {
    Command::new("git")
        .args(["show", &format!("{branch}:{REVIEW_MD}")])
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| o.stdout)
}

/// 從工作樹讀取資料夾層級 REVIEW.md（FR-110-02）。
/// 檔案不存在回傳 Ok(None)；讀取失敗回傳 Err（不中止審查，由呼叫端記錄）。
fn read_review_from_fs(root: &Path, dir: &Path) -> Result<Option<Vec<u8>>, String> {
    let path = root.join(dir).join(REVIEW_MD);
    match std::fs::read(&path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

#[cfg(test)]
mod tests;
