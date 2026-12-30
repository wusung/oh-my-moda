//! `edit` 找不到或不唯一時，附加的位置說明（規則 4、5）。
//! 純函式，不讀檔；`content` 與 `old` 均已正規化為 `\n`。

/// 檔案超過此行數不找最接近位置（規則 8）。
const MAX_FILE_LINES: usize = 20_000;
/// old_string 超過此行數不找最接近位置（規則 8）。
const MAX_OLD_LINES: usize = 200;
/// 最多列出幾個相符起始行號。
const MAX_MATCH_LINES: usize = 10;
/// 最多列出幾個不符行號。
const MAX_MISMATCH_LINES: usize = 5;

/// 不唯一的完整訊息。
pub(super) fn not_unique(content: &str, old: &str) -> String {
    let count = content.matches(old).count();
    let mut msg = format!(
        "Found {count} matches of the string to replace, but replace_all is false. To replace all occurrences, set replace_all to true. To replace only one occurrence, please provide more context to uniquely identify the instance.\nString: {old}"
    );
    let mut lines: Vec<usize> = content
        .match_indices(old)
        .map(|(byte, _)| line_number(content, byte))
        .collect();
    lines.dedup();
    let shown: Vec<usize> = lines.iter().take(MAX_MATCH_LINES).cloned().collect();
    let more = lines.len().saturating_sub(shown.len());
    let listed = shown
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let tail = if more > 0 { format!(" and {more} more") } else { String::new() };
    format!("{msg}\nMatches start at lines {listed}{tail}.")
}

/// 找不到的完整訊息。
pub(super) fn not_found(content: &str, old: &str) -> String {
    let mut msg = format!("String to replace not found in file.\nString: {old}");

    // 規則 8：成本上限，超過就不找最接近位置。
    if content.lines().count() > MAX_FILE_LINES || old.lines().count() > MAX_OLD_LINES {
        return msg;
    }

    // 字面的 \n 換成真正換行後能唯一比對到。
    if old.contains("\\n") {
        let real = old.replace("\\n", "\n");
        if content.matches(&real).count() == 1 {
            return format!("{msg}\nold_string contains a literal \\n; use real line breaks.");
        }
    }

    // 最接近的位置。
    if let Some(closest) = closest_text(content, old) {
        msg = format!("{msg}\n{closest}");
    }

    msg
}

/// 檔案中位置（行號，從 1 起算）：相符處之前的 `\n` 個數加 1。
fn line_number(content: &str, byte: usize) -> usize {
    content[..byte].matches('\n').count() + 1
}

/// 最接近的連續區段。相符的非空白行少於一半時回傳 None。
fn closest_text(content: &str, old: &str) -> Option<String> {
    let old_lines: Vec<&str> = old.lines().collect();
    let first = old_lines.iter().position(|l| !l.trim().is_empty())?;
    let last = old_lines.iter().rposition(|l| !l.trim().is_empty())?;
    let core: Vec<&str> = old_lines[first..=last].to_vec();
    let n = core.len();
    if n == 0 {
        return None;
    }

    let nonblank_total = core.iter().filter(|l| !l.trim().is_empty()).count();
    if nonblank_total == 0 {
        return None;
    }

    let content_lines: Vec<&str> = content.lines().collect();
    if content_lines.len() < n {
        return None;
    }

    let mut best_start: Option<usize> = None;
    let mut best_match = 0usize;
    let mut best_mismatches: Vec<usize> = Vec::new();

    for start in 0..=content_lines.len() - n {
        let mut match_count = 0usize;
        let mut mismatches: Vec<usize> = Vec::new();
        for (offset, core_line) in core.iter().enumerate() {
            let cl = content_lines.get(start + offset)?;
            let ct = cl.trim();
            let cc = core_line.trim();
            if ct.is_empty() && cc.is_empty() {
                continue;
            }
            if ct == cc {
                match_count += 1;
            } else {
                mismatches.push(offset + 1); // old_string 原本行，從 1 起算
            }
        }
        if match_count > best_match {
            best_match = match_count;
            best_start = Some(start);
            best_mismatches = mismatches;
        }
    }

    let start = best_start?;
    if best_match * 2 < nonblank_total {
        return None; // 少於一半，不附加
    }

    let end_line = start + n;
    let start_line = start + 1;
    let mismatch_old_lines: Vec<usize> = best_mismatches
        .iter()
        .map(|&o| first + o + 1) // old_string 原本行號（從 1 起算）
        .take(MAX_MISMATCH_LINES)
        .collect();
    let line_ref = if !mismatch_old_lines.is_empty() {
        let listed = mismatch_old_lines
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        if mismatch_old_lines.len() == 1 {
            format!("; line {listed} of old_string does not match")
        } else {
            format!("; lines {listed} of old_string do not match")
        }
    } else {
        String::new()
    };

    Some(format!(
        "The closest text is at lines {start_line}-{end_line}{line_ref}. Read those lines again before retrying."
    ))
}

#[cfg(test)]
mod tests;
