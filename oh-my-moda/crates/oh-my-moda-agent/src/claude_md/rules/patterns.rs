//! `paths` 的大括號展開與預算（REQ-182 FR-182-05、06）。

/// 一個規則檔展開後的樣式數上限；沒有大括號的樣式不計。
const MAX_PATTERNS: usize = 1000;
/// 展開後的總位元組上限。
const MAX_BYTES: usize = 4 << 20;

/// 展開後的樣式；`None` 表示啟動時載入（沒有樣式，或每一個都是 `**`）。
pub(super) fn expand(paths: &[String]) -> Option<Vec<String>> {
    let (mut count, mut bytes) = (MAX_PATTERNS, MAX_BYTES);
    let mut out = Vec::new();
    for path in paths {
        if group(path).is_none() {
            out.push(path.clone());
            continue;
        }
        match braces(path, count, bytes) {
            Some(expanded) => {
                count -= expanded.len();
                bytes -= size(&expanded);
                out.extend(expanded);
            }
            // 超過預算：以原樣比對，其中的大括號只是文字。
            None => {
                oh_my_moda_config::debug::log("rules", "a `paths` pattern exceeds the brace expansion limit and is used as is");
                out.push(path.clone());
            }
        }
    }
    // `目錄/**` 與 `目錄` 相同（Claude Code 2.1.358 實測，任何深度的同名目錄都算）。
    let out: Vec<String> = out.iter().map(|p| p.strip_suffix("/**").unwrap_or(p)).filter(|p| !p.is_empty()).map(str::to_string).collect();
    out.iter().any(|p| p != "**").then_some(out)
}

fn size(patterns: &[String]) -> usize {
    patterns.iter().map(String::len).sum()
}

/// 展開所有大括號；超過上限時為 `None`。
fn braces(pattern: &str, count: usize, bytes: usize) -> Option<Vec<String>> {
    let (mut pending, mut done) = (vec![pattern.to_string()], Vec::new());
    let mut used = pattern.len();
    while let Some(text) = pending.pop() {
        let Some((before, choices, after)) = group(&text) else {
            done.push(text);
            continue;
        };
        used -= text.len();
        for choice in split_top_level(choices).collect::<Vec<_>>().into_iter().rev() {
            used += before.len() + choice.len() + after.len();
            if used > bytes || pending.len() + done.len() >= count {
                return None;
            }
            pending.push(format!("{before}{choice}{after}"));
        }
    }
    Some(done)
}

/// 第一組成對的大括號：（之前, 內容, 之後）。空的 `{}` 與不成對的大括號是文字。
fn group(text: &str) -> Option<(&str, &str, &str)> {
    let mut open: Vec<usize> = Vec::new();
    let mut first: Option<(usize, usize)> = None;
    for (at, c) in text.char_indices() {
        match c {
            '{' => open.push(at),
            '}' => {
                let Some(start) = open.pop().filter(|start| at > start + 1) else { continue };
                if first.is_none_or(|(known, _)| start < known) {
                    first = Some((start, at));
                }
            }
            _ => {}
        }
    }
    first.map(|(start, end)| (&text[..start], &text[start + 1..end], &text[end + 1..]))
}

/// 以大括號外的逗號切開。
pub(super) fn split_top_level(text: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0usize;
    text.split(move |c| {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ',' && depth == 0
    })
}

#[cfg(test)]
mod tests;
