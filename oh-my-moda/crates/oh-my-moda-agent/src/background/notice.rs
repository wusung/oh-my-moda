//! 通知文字與跳脫（REQ-406、REQ-407）。
//!
//! 結果、錯誤、描述都是不可信內容。`contain` 把其中與通知格式同名的標籤
//!（`task-notification`、`task-id`、`tool-use-id`、`output-file`、`status`、`summary`、`note`、`result`、`usage`、`system-reminder`，
//! 不分大小寫、含結尾標籤）的 `<` 換成 `&lt;`。其他 `<` 不變，程式碼才不會走樣。

use super::jobs::Job;

/// 通知的外層聲明：非使用者輸入，不構成同意。多則合併。
pub(crate) fn wrap(notices: &[String]) -> String {
    if notices.is_empty() {
        return String::new();
    }
    let mut out = String::from("[SYSTEM NOTIFICATION - NOT USER INPUT]\n");
    for n in notices {
        out.push_str(n);
        out.push('\n');
    }
    out
}

/// 產生單一項目的通知文字（REQ-406、407 的格式）。
/// `Completed` 輸出 `<result>` 與 `<usage>`；`Failed` 輸出 `<result>` 含錯誤與部分輸出。
pub(crate) fn text(job: &Job) -> String {
    let desc = describe(job);
    let status = match &job.state {
        super::jobs::State::Completed => "completed",
        super::jobs::State::Failed => "failed",
        super::jobs::State::Stopped(_) => "killed",
        _ => "running",
    };
    let summary = match &job.state {
        super::jobs::State::Stopped(reason) => match reason {
            super::jobs::StopReason::Timeout => format!("Background task \"{desc}\" was stopped after reaching its background time limit"),
            super::jobs::StopReason::OutputLimit => format!("Background task \"{desc}\" was stopped: output exceeded the limit"),
            super::jobs::StopReason::SubagentEnd => format!("Background task \"{desc}\" was stopped: subagent ended"),
            super::jobs::StopReason::Leave => format!("Background task \"{desc}\" was stopped: session left"),
            super::jobs::StopReason::User => format!("Background task \"{desc}\" was stopped by user"),
        },
        super::jobs::State::Completed => format!("Background task \"{desc}\" completed"),
        super::jobs::State::Failed => {
            if let Some(outcome) = &job.outcome {
                match outcome {
                    super::jobs::Outcome::Failed { error, partial } => {
                        match partial {
                            Some(p) => format!("Background task \"{desc}\" failed: {error} (partial output: {p})"),
                            None => format!("Background task \"{desc}\" failed: {error}"),
                        }
                    }
                    _ => format!("Background task \"{desc}\" failed"),
                }
            } else {
                format!("Background task \"{desc}\" failed")
            }
        }
        _ => format!("Background task \"{desc}\" is running"),
    };

    let id = contain(&job.id);
    let summary = contain(&summary);

    // result / usage 區塊：僅有 outcome 時輸出。
    let result_block = match &job.outcome {
        Some(super::jobs::Outcome::Completed { result, usage }) => {
            let result = contain(result);
            let usage_block = match usage {
                Some(u) => {
                    format!(
                        "<usage><tokens>{}</tokens><tool_uses>{}</tool_uses><duration_ms>{}</duration_ms></usage>",
                        u.tokens, u.tool_uses, u.duration.as_millis()
                    )
                }
                None => String::new(),
            };
            format!("<result>{result}</result>{usage_block}")
        }
        Some(super::jobs::Outcome::Failed { error, partial }) => {
            let error = contain(error);
            match partial {
                Some(p) => format!("<result>{error} (partial output: {})</result>", contain(p)),
                None => format!("<result>{error}</result>"),
            }
        }
        None => String::new(),
    };

    format!(
        "<task-notification>\n<task-id>{id}</task-id>\n<status>{status}</status>\n<summary>{summary}</summary>\n{result_block}\n</task-notification>"
    )
}

/// 描述；沒有時用種類的預設文字。
fn describe(job: &Job) -> String {
    match &job.kind {
        super::jobs::Kind::Mcp { server, tool } => format!("MCP {server}/{tool}"),
        super::jobs::Kind::Agent { agent_type, description, .. } => {
            if description.is_empty() {
                format!("Agent {agent_type}")
            } else {
                description.clone()
            }
        }
    }
}

/// 把不可信內容中的通知標籤字元跳脫，避免冒充標籤。
/// 只把匹配標籤的 `<` 換成 `&lt;`，其餘字元（含 `>` 和標籤內容）原樣保留。
fn contain(untrusted: &str) -> String {
    const TAGS: &[&str] = &[
        "task-notification", "task-id", "tool-use-id", "output-file", "status",
        "summary", "note", "result", "usage", "system-reminder",
    ];
    let mut out = String::with_capacity(untrusted.len());
    let mut chars = untrusted.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            // 看看後面是否跟著已知標籤名（不分大小寫，允許結尾標籤 `</...>`）。
            let mut tag_start = chars.clone();
            let mut slash = false;
            if tag_start.peek() == Some(&'/') {
                slash = true;
                tag_start.next();
            }
            let mut tag = String::new();
            for c in tag_start {
                if c.is_ascii_alphanumeric() || c == '-' {
                    tag.push(c);
                } else {
                    break;
                }
            }
            if TAGS.iter().any(|t| t.eq_ignore_ascii_case(&tag)) {
                out.push_str("&lt;");
                continue;
            }
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests;
