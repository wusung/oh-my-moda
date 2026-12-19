//! findings 篩選與輸出（REQ-276 FR-276-05／06／07）。
//!
//! 編號清單，每筆含 `檔案:行號`、說明、標籤與建議修法；無 findings 時輸出
//! `Code review found no issues.`；不以原始 JSON 結尾。

use super::{ReviewFinding, Tag};

/// 無 findings 時的固定訊息（FR-276-05）。
pub const NO_ISSUES: &str = "Code review found no issues.";

/// 篩選結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub findings: Vec<ReviewFinding>,
    /// 因 Nit／Pre-existing 預設隱藏而未顯示的筆數。
    pub hidden_minor: usize,
    /// 因 `--max-findings` 上限而未顯示的筆數。
    pub truncated: usize,
}

/// 依顯示旗標與上限篩選；重要（無標籤）者排前面。
pub fn select(findings: Vec<ReviewFinding>, show_nits: bool, show_pre_existing: bool, max: Option<usize>) -> Shown {
    let total = findings.len();
    let mut kept: Vec<ReviewFinding> = findings
        .into_iter()
        .filter(|f| (show_nits || !f.has(Tag::Nit)) && (show_pre_existing || !f.has(Tag::PreExisting)))
        .collect();
    let hidden_minor = total - kept.len();
    kept.sort_by_key(|f| f.has(Tag::Nit) || f.has(Tag::PreExisting));
    let truncated = match max {
        Some(n) if kept.len() > n => {
            let t = kept.len() - n;
            kept.truncate(n);
            t
        }
        _ => 0,
    };
    Shown { findings: kept, hidden_minor, truncated }
}

fn location(f: &ReviewFinding) -> String {
    match f.finding.line {
        Some(l) => format!("{}:{l}", f.finding.file),
        None => f.finding.file.clone(),
    }
}

/// 單筆 finding 的文字（輸出與 `--comment` 共用）。
pub fn finding_text(f: &ReviewFinding) -> (String, String) {
    let tags: String = f.tags.iter().map(|t| format!(" [{}]", t.label())).collect();
    let head = format!("{} — {}{tags}", location(f), f.finding.message);
    let fix = if f.suggestion.is_empty() { "see the description above".to_string() } else { f.suggestion.clone() };
    (head, format!("Suggested fix: {fix}"))
}

/// 組出最終輸出。
pub fn render(header: &str, shown: &Shown) -> String {
    let mut out = String::new();
    if shown.findings.is_empty() {
        out.push_str(NO_ISSUES);
    } else {
        out.push_str(header);
        out.push('\n');
        for (i, f) in shown.findings.iter().enumerate() {
            let (head, fix) = finding_text(f);
            out.push_str(&format!("\n{}. {head}\n   {fix}\n", i + 1));
        }
    }
    if shown.hidden_minor > 0 {
        out.push_str(&format!(
            "\n({} minor finding(s) hidden; show them with --include-nits / --include-pre-existing)",
            shown.hidden_minor
        ));
    }
    if shown.truncated > 0 {
        out.push_str(&format!(
            "\n({} more finding(s) not shown; raise the limit with --max-findings <n>|all)",
            shown.truncated
        ));
    }
    out.trim_end().to_string()
}
