//! `--fix`：審查後把 findings 套用到工作樹（REQ-276 FR-276-09）。
//!
//! 以背景 subagent 請模型產生 unified diff，再以 `git apply` 套用；套用失敗時
//! 工作樹不變並回報原因。

use std::sync::Arc;

use oh_my_moda_model::Model;

use super::format::finding_text;
use super::git::ReviewEnv;
use super::ReviewFinding;

/// 修正 prompt。
pub fn fix_prompt(diff: &str, findings: &[ReviewFinding]) -> String {
    let mut list = String::new();
    for (i, f) in findings.iter().enumerate() {
        let (head, fix) = finding_text(f);
        list.push_str(&format!("{}. {head}\n   {fix}\n", i + 1));
    }
    format!(
        "You are a code fixing subagent. Produce a unified diff (git format, paths prefixed a/ and b/, relative to the \
         repository root) that fixes the findings below in the current working tree. Answer with ONLY the diff inside \
         a ```diff fenced block.\n\n<findings>\n{list}</findings>\n\n<reviewed_diff>\n{diff}\n</reviewed_diff>\n"
    )
}

/// 從模型輸出取出 patch（```diff 圍欄，或以 `diff --git`／`--- ` 開頭的內容）。
pub fn extract_patch(text: &str) -> Option<String> {
    for fence in ["```diff", "```patch", "```"] {
        if let Some(start) = text.find(fence) {
            let body = &text[start + fence.len()..];
            let body = body.strip_prefix('\n').unwrap_or(body);
            if let Some(end) = body.find("```") {
                let patch = body[..end].to_string();
                if !patch.trim().is_empty() {
                    return Some(patch);
                }
            }
        }
    }
    let t = text.trim_start();
    (t.starts_with("diff --git") || t.starts_with("--- ")).then(|| t.to_string())
}

/// 產生並套用修正；回傳給使用者的一行說明。
pub async fn apply(model: Arc<dyn Model>, env: &ReviewEnv, diff: &str, findings: &[ReviewFinding]) -> Result<String, String> {
    if findings.is_empty() {
        return Ok("--fix: nothing to fix.".to_string());
    }
    let prompt = fix_prompt(diff, findings);
    let text = tokio::spawn(async move { model.generate(&prompt, None).await })
        .await
        .map_err(|e| format!("--fix subagent failed: {e}"))?
        .map_err(|e| format!("--fix subagent model error: {e}"))?
        .text;
    let mut patch = extract_patch(&text).ok_or("--fix: the fix subagent returned no patch; working tree unchanged")?;
    if !patch.ends_with('\n') {
        patch.push('\n');
    }
    let path = env.git_dir()?.join("ommd-code-review-fix.patch");
    std::fs::write(&path, &patch).map_err(|e| format!("--fix: cannot write patch: {e}"))?;
    let p = path.to_string_lossy().to_string();
    let out = env.run("git", &["apply", "--recount", "--whitespace=nowarn", &p])?;
    let _ = std::fs::remove_file(&path);
    if out.ok {
        Ok(format!("--fix: applied fixes for {} finding(s) to the working tree.", findings.len()))
    } else {
        Err(format!("--fix: patch did not apply ({}); working tree unchanged", out.stderr))
    }
}
