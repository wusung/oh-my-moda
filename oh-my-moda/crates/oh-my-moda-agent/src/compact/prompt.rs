//! 摘要指示與「接續對話」的開頭文字（REQ-310 裁決 3、6）。

const SUMMARY_REQUEST: &str = "CRITICAL: Respond with TEXT ONLY. Do NOT call any tools.

Create a detailed summary of the conversation so far so the work can continue without the full transcript. First write your reasoning inside <analysis> tags, then write the final summary inside <summary> tags.

The summary must contain these nine sections:
1. Primary Request and Intent
2. Key Technical Concepts
3. Files and Code Sections (paths and important snippets)
4. Errors and Fixes
5. Problem Solving
6. All User Messages (list every user message)
7. Pending Tasks
8. Current Work
9. Next Step

Rules:
- Quote any safety constraints or prohibitions the user stated, word for word.
- Record every check that was performed and its result.
- Follow any compact instructions in the project instruction files (for example AGENTS.md, section \"Compact instructions\").";

/// 摘要請求文字；`instructions` 非空白時於最後加 `Additional Instructions:` 與原文。
pub fn summary_request(instructions: Option<&str>) -> String {
    match instructions.map(str::trim).filter(|s| !s.is_empty()) {
        Some(extra) => format!("{SUMMARY_REQUEST}\n\nAdditional Instructions:\n{extra}"),
        None => SUMMARY_REQUEST.to_string(),
    }
}

/// 壓縮後注入的內容：開頭說明、用過的工具名稱（一行，去重、依字母序；沒有則省略）、
/// 摘要、會話紀錄檔絕對路徑（不保存時省略）。
///
/// `extra`：中途壓縮時附加的接續指示（REQ-310 FR-310-16，裁決 3）；手動壓縮傳 `None`，文字不變。
pub fn continuation_text(summary: &str, tools: &[String], transcript: Option<&str>, extra: Option<&str>) -> String {
    let mut out = String::from(
        "This session is being continued from a previous conversation that ran out of context. The conversation is summarized below.\n",
    );
    let mut names: Vec<&str> = tools.iter().map(String::as_str).collect();
    names.sort_unstable();
    names.dedup();
    if !names.is_empty() {
        out.push_str(&format!("Tools used: {}\n", names.join(", ")));
    }
    out.push('\n');
    out.push_str(summary.trim());
    if let Some(path) = transcript {
        out.push_str(&format!("\n\nFull transcript: {path}"));
    }
    if let Some(extra) = extra {
        out.push_str(&format!("\n\n{extra}"));
    }
    out
}
