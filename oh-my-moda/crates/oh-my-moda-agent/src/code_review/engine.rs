//! 背景審查引擎（REQ-276 FR-276-05、FR-276-11；lead 裁決 OQ-1）。
//!
//! 每個審查 subagent 在獨立的 tokio task 以全新 prompt 呼叫模型，中間輸出不寫入
//! 主對話歷史；只有整理後的 findings 回到呼叫端。high 以上再跑一輪逐筆驗證。

use std::collections::HashSet;
use std::sync::Arc;

use oh_my_moda_model::Model;
use serde_json::Value;

use super::level::{ReviewPlan, Reviewer};
use super::{Finding, ReviewFinding, Severity, Tag};

/// diff 送入 prompt 的上限（字元）；超過時截斷並註明。
const MAX_DIFF_CHARS: usize = 200_000;

fn clip(diff: &str) -> String {
    if diff.chars().count() <= MAX_DIFF_CHARS {
        return diff.to_string();
    }
    let head: String = diff.chars().take(MAX_DIFF_CHARS).collect();
    format!("{head}\n[diff truncated after {MAX_DIFF_CHARS} characters]\n")
}

/// 超過上限時，沒有完整送出的檔案（依 `diff --git` 段落）。
pub fn unreviewed_files(diff: &str) -> Vec<String> {
    let mut files = Vec::new();
    let (mut end, mut name) = (0, None);
    for line in diff.split_inclusive('\n') {
        if let Some(header) = line.strip_prefix("diff --git ") {
            name = header.trim_end().rsplit_once(" b/").map(|(_, b)| b.to_string());
        }
        end += line.chars().count();
        if end > MAX_DIFF_CHARS {
            files.extend(name.take());
        }
    }
    files
}

/// REVIEW.md 規則段（REQ-110）；只給負責規範的審查代理，沒有規則時為空字串。
fn review_md_section(reviewer: Reviewer, review_md: Option<&str>) -> String {
    match (reviewer, review_md) {
        (Reviewer::Combined | Reviewer::ClaudeMd, Some(rules)) => format!(
            "Also report violations of the REVIEW.md rules below, including style or documentation rules. \
             Apply each file only to the changed files it covers. Tag these findings \"REVIEW.md\" and name the \
             REVIEW.md path in the summary. When a REVIEW.md rule conflicts with the instructions above, the rule decides \
             what to report; the answer format never changes.\n\n<review_md>\n{rules}\n</review_md>\n\n"
        ),
        _ => String::new(),
    }
}

/// 審查 subagent 的 prompt。
pub fn reviewer_prompt(reviewer: Reviewer, diff: &str, claude_md: Option<&str>, review_md: Option<&str>) -> String {
    let rules = claude_md.unwrap_or("(no CLAUDE.md rules found)");
    format!(
        "You are a code review subagent. Review the diff below and report only {focus}.\n\
         Do not report cleanups, style or refactoring suggestions.\n\
         Tag a finding \"Pre-existing\" when the bug already existed before this change (not on lines the diff adds), \
         \"Nit\" when it is minor, \"Security\" when it is a security issue. Untagged findings are important.\n\
         Answer with ONLY a JSON array (no prose). Each element: \
         {{\"file\": \"path/in/repo\", \"line\": <line number in the new file or null>, \
         \"summary\": \"what is wrong\", \"suggestion\": \"how to fix it\", \"tags\": [\"Nit\"|\"Pre-existing\"|\"Security\"]}}. \
         Answer [] when there are no issues.\n\n\
         <claude_md>\n{rules}\n</claude_md>\n\n{review_md}<diff>\n{diff}\n</diff>\n",
        focus = reviewer.focus(),
        review_md = review_md_section(reviewer, review_md),
        diff = clip(diff),
    )
}

/// 驗證輪的 prompt；附上 REVIEW.md 規則，避免規則違反被當成不成立而剔除。
pub fn verify_prompt(diff: &str, findings: &[ReviewFinding], review_md: Option<&str>) -> String {
    let rules = review_md
        .map(|r| format!("A violation of these REVIEW.md rules is a real problem:\n<review_md>\n{r}\n</review_md>\n\n"))
        .unwrap_or_default();
    let mut list = String::new();
    for (i, f) in findings.iter().enumerate() {
        let line = f.finding.line.map(|l| format!(":{l}")).unwrap_or_default();
        list.push_str(&format!("{}. {}{} — {}\n", i + 1, f.finding.file, line, f.finding.message));
    }
    format!(
        "You are verifying code review findings. For each numbered finding below, check the diff and decide \
         whether it is a real problem. Answer with ONLY a JSON array of the numbers that hold, e.g. [1, 3]; \
         answer [] when none hold.\n\n{rules}<findings>\n{list}</findings>\n\n<diff>\n{diff}\n</diff>\n",
        diff = clip(diff),
    )
}

/// 從模型文字中取出第一個 JSON 陣列（容許 ```json 圍欄與前後文字）。
pub fn extract_json_array(text: &str) -> Option<Vec<Value>> {
    if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(text.trim()) {
        return Some(a);
    }
    let start = text.find('[')?;
    let end = text.rfind(']')?;
    if end <= start {
        return None;
    }
    match serde_json::from_str::<Value>(&text[start..=end]) {
        Ok(Value::Array(a)) => Some(a),
        _ => None,
    }
}

fn str_field<'a>(obj: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter().find_map(|k| obj.get(*k).and_then(Value::as_str)).unwrap_or("")
}

/// 解析單一審查 subagent 的輸出。
pub fn parse_findings(text: &str, reviewer: Reviewer) -> Result<Vec<ReviewFinding>, String> {
    let items = extract_json_array(text)
        .ok_or_else(|| format!("review subagent `{}` returned no JSON findings array", reviewer.name()))?;
    let mut out = Vec::new();
    for item in &items {
        let file = str_field(item, &["file", "path"]).trim().to_string();
        let message = str_field(item, &["summary", "message", "description"]).trim().to_string();
        if file.is_empty() || message.is_empty() {
            continue;
        }
        let line = item.get("line").and_then(Value::as_u64).map(|l| l as usize);
        let mut tags: Vec<Tag> = item
            .get("tags")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).filter_map(Tag::parse).collect())
            .unwrap_or_default();
        if reviewer == Reviewer::Security {
            tags.push(Tag::Security);
        }
        tags.sort();
        tags.dedup();
        let severity = if tags.contains(&Tag::Nit) { Severity::Info } else { Severity::Error };
        out.push(ReviewFinding {
            finding: Finding { branch: String::new(), file, line, message, severity },
            tags,
            suggestion: str_field(item, &["suggestion", "fix", "suggested_fix"]).trim().to_string(),
        });
    }
    Ok(out)
}

/// 依（檔案、行號、說明）去重，保留先出現者並合併標籤。
pub fn dedup(findings: Vec<ReviewFinding>) -> Vec<ReviewFinding> {
    let mut out: Vec<ReviewFinding> = Vec::new();
    for f in findings {
        let key = |x: &ReviewFinding| (x.finding.file.clone(), x.finding.line, x.finding.message.to_lowercase());
        match out.iter_mut().find(|o| key(o) == key(&f)) {
            Some(existing) => {
                existing.tags.extend(f.tags);
                existing.tags.sort();
                existing.tags.dedup();
            }
            None => out.push(f),
        }
    }
    out
}

/// 驗證輪：保留模型確認成立者；輸出無法解析時保留全部（不靜默丟棄）。
/// 回傳保留後的 findings 與驗證模型呼叫的累計 token 數。
pub async fn verify_findings(
    model: &Arc<dyn Model>,
    diff: &str,
    findings: Vec<ReviewFinding>,
    review_md: Option<&str>,
) -> (Vec<ReviewFinding>, u64) {
    let prompt = verify_prompt(diff, &findings, review_md);
    let Ok(g) = model.generate(&prompt, None).await else {
        return (findings, 0);
    };
    let tokens = g
        .usage
        .map(|u| u.total_input_tokens() + u.output_tokens)
        .unwrap_or(0);
    let Some(items) = extract_json_array(&g.text) else {
        return (findings, tokens);
    };
    let keep: HashSet<usize> = items.iter().filter_map(Value::as_u64).map(|n| n as usize).collect();
    let kept = findings
        .into_iter()
        .enumerate()
        .filter(|(i, _)| keep.contains(&(i + 1)))
        .map(|(_, f)| f)
        .collect();
    (kept, tokens)
}

/// 單一審查代理的結果：成功為 findings，失敗為錯誤說明（模型錯誤或輸出無法解析）。
pub type ReviewerOutcome = (Reviewer, Result<Vec<ReviewFinding>, String>);

/// 依計畫並行執行全部審查代理，逐一回傳結果（不因單一代理失敗而中止；REQ-060 FR-060-12）。
///
/// 以 `join_all` 在同一個 future 內並行：外層逾時（FR-060-08）丟棄此 future 即中止全部請求。
/// 回傳結果與所有審查 subagent 模型呼叫的累計 token 數（input＋output，端點未回報時為 0）。
pub async fn run_reviewers(
    model: &Arc<dyn Model>,
    plan: &ReviewPlan,
    diff: &str,
    rules: Option<&str>,
    review_md: Option<&str>,
) -> (Vec<ReviewerOutcome>, u64) {
    let calls = plan.reviewers.iter().map(|&reviewer| {
        let prompt = reviewer_prompt(reviewer, diff, rules, review_md);
        let m = Arc::clone(model);
        async move {
            let (result, tokens) = match m.generate(&prompt, None).await {
                Ok(g) => (
                    parse_findings(&g.text, reviewer),
                    g.usage
                        .map(|u| u.total_input_tokens() + u.output_tokens)
                        .unwrap_or(0),
                ),
                Err(e) => (
                    Err(format!("review subagent `{}` model error: {e}", reviewer.name())),
                    0,
                ),
            };
            (reviewer, result, tokens)
        }
    });
    let mut out = Vec::new();
    let mut total = 0u64;
    for (reviewer, result, tokens) in futures::future::join_all(calls).await {
        out.push((reviewer, result));
        total += tokens;
    }
    (out, total)
}

/// 依計畫並行執行審查 subagent，必要時再驗證一輪；任一代理失敗即回錯（REQ-276）。
/// 回傳 findings 與全部模型呼叫的累計 token 數（input＋output）。
pub async fn run_review(
    model: Arc<dyn Model>,
    plan: &ReviewPlan,
    diff: &str,
    claude_md: Option<&str>,
    review_md: Option<&str>,
) -> Result<(Vec<ReviewFinding>, u64), String> {
    if diff.trim().is_empty() {
        return Ok((Vec::new(), 0));
    }
    let (all, tokens) = run_reviewers(&model, plan, diff, claude_md, review_md).await;
    let mut total = tokens;
    let mut findings = Vec::new();
    for (_, result) in all {
        findings.extend(result?);
    }
    let findings = dedup(findings);
    if plan.verify && !findings.is_empty() {
        let (kept, vtokens) = verify_findings(&model, diff, findings, review_md).await;
        total += vtokens;
        return Ok((kept, total));
    }
    Ok((findings, total))
}
