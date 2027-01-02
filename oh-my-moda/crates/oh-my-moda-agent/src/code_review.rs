//! `/code-review` 本機程式碼審查（REQ-276）與 `--stack` 堆疊分支審查（REQ-265）。
//!
//! REQ-276 的指令本體在子模組：`args`（參數）、`level`（effort → 審查計畫）、
//! `session`（會話沿用值）、`target`（target 解析與 diff）、`engine`（背景審查）、
//! `background`（互動模式背景執行與完成通知）、`format`（輸出）、`comment`（`--comment`）、`fix`（`--fix`）、`review_rules`（REVIEW.md，REQ-110）、`command`（分派入口）；
//! `ultra` 為 `ommd ultrareview`／`/code-review ultra` 的本機多代理審查（REQ-060）。
//!
//! 一次審查目標分支與其堆疊上的所有分支，審查發現按分支分組（FR-265-02）；
//! 搭配 `--comment` 時，每個發現發送到對應分支的 pull request（FR-265-03）。
//! 單一分支審查不受影響（NFR-265-01）。實際 PR 發布由平台層負責，本模組
//! 不直接執行 gh（交接單 §7）。

pub mod args;
pub mod background;
pub mod command;
pub mod comment;
pub mod engine;
pub mod fix;
pub mod format;
pub mod git;
pub mod level;
pub mod review_rules;
mod scope;
pub mod session;
pub mod target;
pub mod ultra;

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// 審查發現的嚴重程度。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
    Error,
}

/// 單一審查發現。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// 發現所在分支。
    pub branch: String,
    /// 相關檔案路徑。
    pub file: String,
    /// 相關行號（未知時為 None）。
    pub line: Option<usize>,
    /// 發現說明。
    pub message: String,
    pub severity: Severity,
}

/// `/code-review` finding 標籤（REQ-276 FR-276-05）；無標籤即視為重要。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tag {
    PreExisting,
    Nit,
    Security,
    ReviewMd,
}

impl Tag {
    /// 輸出用標籤文字。
    pub fn label(self) -> &'static str {
        match self {
            Tag::PreExisting => "Pre-existing",
            Tag::Nit => "Nit",
            Tag::Security => "Security",
            Tag::ReviewMd => "REVIEW.md",
        }
    }

    /// 解析模型回傳的標籤（不分大小寫，容許 `pre_existing` 等寫法）。
    pub fn parse(s: &str) -> Option<Tag> {
        let norm: String = s.trim().to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
        match norm.as_str() {
            "preexisting" => Some(Tag::PreExisting),
            "nit" | "minor" => Some(Tag::Nit),
            "security" => Some(Tag::Security),
            "review.md" | "reviewmd" => Some(Tag::ReviewMd),
            _ => None,
        }
    }
}

/// `/code-review` 的單筆 finding：沿用 [`Finding`]，加上標籤與建議修法（REQ-276）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFinding {
    pub finding: Finding,
    pub tags: Vec<Tag>,
    /// 建議修法（摘要以此收尾）。
    pub suggestion: String,
}

impl ReviewFinding {
    pub fn has(&self, tag: Tag) -> bool {
        self.tags.contains(&tag)
    }
}

/// 針對某分支 pull request 的評論規劃結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentResult {
    pub branch: String,
    /// 對應 pull request 識別（平台層填寫；本模組不產生）。
    pub pr: Option<String>,
    pub findings: Vec<Finding>,
}

/// 堆疊審查結果：發現已按分支分組。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackedReview {
    pub base_branch: String,
    /// 從基礎分支往上依序排列的分支（包含目標分支）。
    pub branches: Vec<String>,
    /// 按分支分組的發現。
    pub findings_by_branch: BTreeMap<String, Vec<Finding>>,
}

impl StackedReview {
    /// 所有分支的發現總數。
    pub fn total_findings(&self) -> usize {
        self.findings_by_branch.values().map(Vec::len).sum()
    }
}

/// 堆疊偵測與審查錯誤。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackError {
    Git(String),
    BranchNotFound(String),
    NotAGitRepository,
}

impl std::fmt::Display for StackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StackError::Git(e) => write!(f, "git error: {e}"),
            StackError::BranchNotFound(b) => write!(f, "branch not found: {b}"),
            StackError::NotAGitRepository => f.write_str("not a git repository"),
        }
    }
}

impl std::error::Error for StackError {}

/// 執行 git 指令並捕捉標準輸出文字（工作目錄為 `repo`）。
fn git_stdout(repo: &Path, args: &[&str]) -> Result<String, StackError> {
    let output = crate::repo_git::command(repo, args)
        .map_err(|e| StackError::Git(e.to_string()))?
        .output()
        .map_err(|e| StackError::Git(e.to_string()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(StackError::Git(stderr.trim().to_string()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// 列出所有本地分支名稱。
fn list_branches(repo: &Path) -> Result<Vec<String>, StackError> {
    let out = git_stdout(
        repo,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads/"],
    )?;
    Ok(out
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect())
}

/// 取得分支所指向的提交雜湊。
fn branch_tip(repo: &Path, branch: &str) -> Result<String, StackError> {
    git_stdout(repo, &["rev-parse", branch])
}

/// 列出 `base..tip` 區間內的提交，依 topo 順序（最舊在前）。
fn stack_commits(repo: &Path, base: &str, tip: &str) -> Result<Vec<String>, StackError> {
    // --reverse 讓最舊的提交排在最前（堆疊底部先），方便依序排列分支。
    let out = git_stdout(
        repo,
        &["rev-list", "--topo-order", "--reverse", &format!("{base}..{tip}")],
    )?;
    if out.is_empty() {
        return Ok(Vec::new());
    }
    Ok(out.lines().map(|s| s.trim().to_string()).collect())
}

/// 偵測從 `base` 到 `tip` 的堆疊分支（自下而上，包含 tip）。
///
/// 以 `git rev-list --topo-order base..tip` 列出堆疊提交，再找出所指提交
/// 位於該區間的本地分支，依提交在堆疊中的先後排序（FR-265-01）。
pub fn find_stacked_branches(
    repo: &Path,
    base: &str,
    tip: &str,
) -> Result<Vec<String>, StackError> {
    let _ = git_stdout(repo, &["rev-parse", "--is-inside-work-tree"])?; // 確保在 git 倉庫中
    let commits = stack_commits(repo, base, tip)?;
    let commit_set: HashSet<&str> = commits.iter().map(|s| s.as_str()).collect();
    let mut found: Vec<(usize, String)> = Vec::new();
    for branch in list_branches(repo)? {
        if branch == base {
            continue;
        }
        let tip_commit = match branch_tip(repo, &branch) {
            Ok(t) => t,
            Err(_) => continue,
        };
        if commit_set.contains(tip_commit.as_str()) {
            if let Some(pos) = commits.iter().position(|c| c == &tip_commit) {
                found.push((pos, branch));
            }
        }
    }
    found.sort_by_key(|(pos, _)| *pos);
    let mut branches: Vec<String> = found.into_iter().map(|(_, b)| b).collect();
    if !branches.iter().any(|b| b == tip) {
        branches.push(tip.to_string());
    }
    Ok(branches)
}

/// 將審查發現按分支分組（FR-265-02）。
pub fn group_findings_by_branch(findings: Vec<Finding>) -> BTreeMap<String, Vec<Finding>> {
    let mut grouped: BTreeMap<String, Vec<Finding>> = BTreeMap::new();
    for f in findings {
        grouped.entry(f.branch.clone()).or_default().push(f);
    }
    grouped
}

/// 規劃各分支 pull request 評論（FR-265-03）。
///
/// 回傳每個分支應張貼的評論；實際發布由平台層負責，本模組不直接執行 gh。
pub fn plan_comments(
    findings_by_branch: &BTreeMap<String, Vec<Finding>>,
) -> Vec<CommentResult> {
    findings_by_branch
        .iter()
        .map(|(branch, findings)| CommentResult {
            branch: branch.clone(),
            pr: None,
            findings: findings.clone(),
        })
        .collect()
}

/// 執行完整的堆疊審查：偵測堆疊並回傳尚未填入發現的結果。
///
/// 發現的填入由呼叫端的審查引擎完成；本模組負責堆疊偵測與分組架構。
pub fn review_stack(repo: &Path, base: &str, tip: &str) -> Result<StackedReview, StackError> {
    let _ = git_stdout(repo, &["rev-parse", "--is-inside-work-tree"])?; // 確保在 git 倉庫中
    let branches = find_stacked_branches(repo, base, tip)?;
    let findings_by_branch: BTreeMap<String, Vec<Finding>> = BTreeMap::new();
    Ok(StackedReview {
        base_branch: base.to_string(),
        branches,
        findings_by_branch,
    })
}

#[cfg(test)]
mod tests;
