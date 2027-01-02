use crate::tool::{AccessKind, FileUse, HiddenPaths, Tool};
use async_trait::async_trait;
use regex::Regex;
use regex::RegexBuilder;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::any::Any;

/// Grep 預設最多回傳的比對筆數（0＝不限），照 REQ-250 §5.5.1 與 Claude Code 對齊。
const DEFAULT_HEAD_LIMIT: u64 = 250;

/// 將 pattern 中「非合法計數重複」的 `{` / `}` 轉義為 literal，使
/// `Ultrareview {...}` 這類含大括號的 pattern 不再觸發
/// `unclosed counted repetition`；合法的 `{n}`、`{n,}`、`{n,m}` 保持不變，
/// 不改變對外 regex 行為。
fn escape_literal_braces(pattern: &str) -> String {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            // 嘗試解析合法的計數重複：{n}、{n,}、{n,m}
            let mut j = i + 1;
            let mut num = String::new();
            while j < chars.len() && chars[j].is_ascii_digit() {
                num.push(chars[j]);
                j += 1;
            }
            let mut valid_end: Option<usize> = None;
            if !num.is_empty() {
                if j < chars.len() && chars[j] == '}' {
                    valid_end = Some(j); // {n}
                } else if j < chars.len() && chars[j] == ',' {
                    j += 1;
                    let mut num2 = String::new();
                    while j < chars.len() && chars[j].is_ascii_digit() {
                        num2.push(chars[j]);
                        j += 1;
                    }
                    if j < chars.len() && chars[j] == '}' {
                        valid_end = Some(j); // {n,} 或 {n,m}
                    }
                }
            }
            if let Some(end) = valid_end {
                for k in i..=end {
                    out.push(chars[k]);
                }
                i = end + 1;
            } else {
                out.push('\\');
                out.push('{');
                i += 1;
            }
        } else if chars[i] == '}' {
            out.push('\\');
            out.push('}');
            i += 1;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// 單筆比對結果：起始行號（1-based）、結束行號（multiline 跨行時為比對涵蓋的最後一行）、
/// 匹配位元組範圍，與匹配到的文字。
#[derive(Clone, Debug)]
struct MatchInfo {
    line_num: usize,
    end_line: usize,
    start: usize,
    end: usize,
    matched: String,
}

/// Grep 工具的輸入參數，已做非負整數驗證。
struct GrepArgs {
    pattern: String,
    path: String,
    head_limit: u64,
    offset: u64,
    after: usize,
    before: usize,
    case_insensitive: bool,
    show_line_numbers: bool,
    only_match: bool,
    multiline: bool,
}

/// A tool for searching for content matching a regular expression in files.
/// 參數與預設對齊 Claude Code（REQ-250 §5.5.1）：
/// pattern（必填）、path（必填）、head_limit（預設 250，0 不限）、
/// -i（預設 false）、offset（預設 0）、-A/-B/-C/context（預設 0）、
/// -n（預設 true）、-o（預設 false）、multiline（預設 false）。
pub struct GrepTool;

impl GrepTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for GrepTool {
    fn name(&self) -> String {
        "grep".to_string()
    }

    fn description(&self) -> String {
        "Search for content matching a regular expression in files. Prefer over bash grep for content searching. path is required.".to_string()
    }

    /// 唯讀工具，Manual 模式免逐次權限詢問（D-095，對標 Claude Code Grep）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "properties": {
                "pattern": {
                    "type": "string",
                    "description": "The regular expression pattern to search for"
                },
                "path": {
                    "type": "string",
                    "description": "The file or directory path to search in"
                },
                "head_limit": {
                    "type": "number",
                    "description": "Maximum number of matches to return. Default 250. 0 means no limit."
                },
                "-i": {
                    "type": "boolean",
                    "description": "Case-insensitive matching (-i). Default false."
                },
                "offset": {
                    "type": "number",
                    "description": "Number of initial matches to skip before returning results. Default 0."
                },
                "-A": {
                    "type": "number",
                    "description": "Lines of context after each match. Default 0."
                },
                "-B": {
                    "type": "number",
                    "description": "Lines of context before each match. Default 0."
                },
                "-C": {
                    "type": "number",
                    "description": "Lines of context around each match (alias of -A and -B). Default 0."
                },
                "context": {
                    "type": "number",
                    "description": "Lines of context around each match (alias of -C). Default 0."
                },
                "-n": {
                    "type": "boolean",
                    "description": "Show line numbers. Default true."
                },
                "-o": {
                    "type": "boolean",
                    "description": "Show only the matching part of each line, not the whole line. Default false."
                },
                "multiline": {
                    "type": "boolean",
                    "description": "Treat the whole file as a single string so the pattern can span multiple lines. Default false."
                }
            },
            "required": ["pattern", "path"]
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        FileUse::path(AccessKind::Search, "path", args)
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        self.invoke_filtered(args, &HiddenPaths::default()).await
    }

    async fn invoke_filtered(&self, args: Value, hidden: &HiddenPaths) -> anyhow::Result<Value> {
        let pargs = read_args(&args)?;
        let regex = build_regex(&pargs.pattern, pargs.case_insensitive, pargs.multiline)?;
        let cap = page_cap(pargs.offset, pargs.head_limit);

        let mut out = GrepOutput::default();
        let mut files: Vec<(String, Vec<String>)> = Vec::new(); // (label, lines)
        let mut entries: Vec<(usize, MatchInfo)> = Vec::new(); // (file_idx, match)
        let mut more = false;

        let path_ref = Path::new(&pargs.path);
        if path_ref.is_file() {
            // 明確指定的單一檔：讀不到就回錯（同 ripgrep）；二進位檔略過並附提示
            let bytes = fs::read(path_ref)
                .map_err(|e| anyhow::anyhow!("{}: {}", pargs.path, e))?;
            if add_file_matches(
                &bytes,
                pargs.path.clone(),
                &regex,
                pargs.multiline,
                &mut files,
                &mut entries,
                cap,
                &mut out,
            ) {
                more = true;
            }
        } else if path_ref.is_dir() {
            // 遞迴搜尋：二進位檔略過（同 ripgrep）；個別檔讀取失敗記入 errors，不讓整次查詢失敗
            more = search_directory(
                pargs.path.clone(),
                &regex,
                pargs.multiline,
                hidden,
                &mut files,
                &mut entries,
                cap,
                &mut out,
            );
        } else {
            return Err(anyhow::anyhow!("Path does not exist: {}", pargs.path));
        }

        // 全域分頁：比對總數超過 offset + head_limit 時才視為截斷（避免誤報）。
        let truncated = more
            || (pargs.head_limit > 0
                && entries.len()
                    > pargs
                        .offset
                        .saturating_add(pargs.head_limit)
                        .min(usize::MAX as u64) as usize);

        // 跳過 offset 筆，再取 head_limit 筆。
        let start = pargs.offset.min(entries.len() as u64) as usize;
        let take = if pargs.head_limit > 0 {
            pargs.head_limit as usize
        } else {
            entries.len() - start
        };
        let take = take.min(entries.len() - start);
        let returned = &entries[start..start + take];

        render_matches(
            returned,
            &files,
            pargs.after,
            pargs.before,
            pargs.show_line_numbers,
            pargs.only_match,
            pargs.multiline,
            &mut out.matches,
        );

        if truncated {
            let next_offset = pargs.offset + returned.len() as u64;
            out.notes.push(format!(
                "[Showing results with pagination = limit: {}; use offset={} to get more results]",
                pargs.head_limit, next_offset
            ));
        }

        Ok(out.into_json())
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

/// 遞迴搜尋目錄：二進位檔略過（同 ripgrep）；個別檔讀取失敗記入 errors，不讓整次查詢失敗。
/// 回傳是否已達到全域上限 `cap`（呼叫端應停止並視為還有更多結果）。
fn search_directory(
    path: String,
    regex: &Regex,
    multiline: bool,
    hidden: &HiddenPaths,
    files: &mut Vec<(String, Vec<String>)>,
    entries: &mut Vec<(usize, MatchInfo)>,
    cap: usize,
    out: &mut GrepOutput,
) -> bool {
    let mut more = false;
    for entry in walkdir::WalkDir::new(&path).into_iter().filter_entry(|e| !hidden.hides(e.path())) {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                out.errors.push(e.to_string());
                continue;
            }
        };
        let entry_path = entry.path();
        if !entry_path.is_file() || (entry.path_is_symlink() && !crate::tool::read_fence::allows(entry_path)) {
            continue;
        }
        let path_label = entry_path.to_string_lossy();
        match fs::read(entry_path) {
            Ok(bytes) => {
                if add_file_matches(
                    &bytes,
                    path_label.to_string(),
                    &regex,
                    multiline,
                    files,
                    entries,
                    cap,
                    out,
                ) {
                    more = true;
                    break;
                }
            }
            Ok(_) => {}
            Err(e) => out.errors.push(format!("{}: {}", path_label, e)),
        }
    }
    more
}

fn read_args(args: &Value) -> anyhow::Result<GrepArgs> {
    let pattern = args.get("pattern")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'pattern' argument"))?
        .to_string();
    let path = args.get("path")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'path' argument"))?
        .to_string();

    let head_limit = read_u64(args, "head_limit")?.unwrap_or(DEFAULT_HEAD_LIMIT);
    let offset = read_u64(args, "offset")?.unwrap_or(0);
    let after = read_u64(args, "-A")?.unwrap_or(0) as usize;
    let before = read_u64(args, "-B")?.unwrap_or(0) as usize;
    let c = read_u64(args, "-C")?.unwrap_or(0) as usize;
    let context = read_u64(args, "context")?.unwrap_or(0) as usize;
    let case_insensitive = args.get("-i").and_then(|v| v.as_bool()).unwrap_or(false);
    let show_line_numbers = args.get("-n").and_then(|v| v.as_bool()).unwrap_or(true);
    let only_match = args.get("-o").and_then(|v| v.as_bool()).unwrap_or(false);
    let multiline = args.get("multiline").and_then(|v| v.as_bool()).unwrap_or(false);

    // -C / context 同時套用到前後文；-A/-B 若也給定則取較大值。
    let around = c.max(context);
    let after = after.max(around);
    let before = before.max(around);

    Ok(GrepArgs {
        pattern,
        path,
        head_limit,
        offset,
        after,
        before,
        case_insensitive,
        show_line_numbers,
        only_match,
        multiline,
    })
}

fn build_regex(pattern: &str, case_insensitive: bool, multiline: bool) -> anyhow::Result<Regex> {
    let mut builder = RegexBuilder::new(&escape_literal_braces(pattern));
    if case_insensitive {
        builder.case_insensitive(true);
    }
    if multiline {
        builder.multi_line(true);
        builder.dot_matches_new_line(true);
    }
    Ok(builder.build()?)
}

fn page_cap(offset: u64, head_limit: u64) -> usize {
    if head_limit > 0 {
        let sum = offset
            .checked_add(head_limit)
            .and_then(|v| v.checked_add(1));
        match sum {
            Some(v) if v <= usize::MAX as u64 => v as usize,
            _ => usize::MAX,
        }
    } else {
        usize::MAX
    }
}

fn read_u64(args: &Value, key: &str) -> anyhow::Result<Option<u64>> {
    match args.get(key) {
        None => Ok(None),
        Some(v) => match v.as_u64() {
            Some(n) => Ok(Some(n)),
            None => Err(anyhow::anyhow!("invalid argument '{}': must be a non-negative integer", key)),
        },
    }
}

/// 在單行模式下逐行掃描，或多行模式下對整份內容掃描，回傳所有比對的 MatchInfo。
fn find_matches(content: &str, regex: &Regex, multiline: bool) -> Vec<MatchInfo> {
    let mut infos = Vec::new();
    if multiline {
        for m in regex.find_iter(content) {
            infos.push(MatchInfo {
                line_num: line_at(content, m.start()),
                end_line: line_at(content, m.end()),
                start: m.start(),
                end: m.end(),
                matched: content[m.start()..m.end()].to_string(),
            });
        }
    } else {
        for (i, line) in content.lines().enumerate() {
            if let Some(m) = regex.find(line) {
                infos.push(MatchInfo {
                    line_num: i + 1,
                    end_line: i + 1,
                    start: m.start(),
                    end: m.end(),
                    matched: line[m.start()..m.end()].to_string(),
                });
            }
        }
    }
    infos
}

/// 傳回 byte 位移 `byte` 所在的行號（1-based）。
fn line_at(content: &str, byte: usize) -> usize {
    content[..byte].chars().filter(|&c| c == '\n').count() + 1
}

/// 讀取單一檔案的位元組，略過二進位檔（附註），否則掃描比對並追加到 entries。
/// 回傳 true 表示已達到全域上限 `cap`，呼叫端應停止並視為還有更多結果。
fn add_file_matches(
    bytes: &[u8],
    label: String,
    regex: &Regex,
    multiline: bool,
    files: &mut Vec<(String, Vec<String>)>,
    entries: &mut Vec<(usize, MatchInfo)>,
    cap: usize,
    out: &mut GrepOutput,
) -> bool {
    if let Some(nul) = nul_offset(bytes) {
        out.notes.push(format!(
            "{}: binary file skipped (found \"\\0\" byte around offset {})",
            label, nul
        ));
        return false;
    }
    let content = String::from_utf8_lossy(bytes);
    let lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
    let fi = files.len();
    files.push((label, lines));
    let infos = find_matches(&content, regex, multiline);
    for info in infos {
        entries.push((fi, info));
        if entries.len() >= cap {
            return true;
        }
    }
    false
}

/// 將返回的比對（已套用 offset／head_limit）渲染成 `path[:line:]content`，
/// 並補上 -A/-B/-C context 行與 -o 僅比對部份。
/// multiline 時，shown 涵蓋每筆比對的全部行（起始行～結束行），同一行的多筆比對不互相覆蓋。
fn render_matches(
    returned: &[(usize, MatchInfo)],
    files: &[(String, Vec<String>)],
    after: usize,
    before: usize,
    show_line_numbers: bool,
    only_match: bool,
    multiline: bool,
    out: &mut Vec<String>,
) {
    if returned.is_empty() {
        return;
    }
    let mut cur_file: Option<usize> = None;
    let mut shown: BTreeSet<usize> = BTreeSet::new();
    // 同一行可有多筆比對（multiline 跨行時尤其常見），以 Vec 避免互相覆蓋。
    let mut match_line: BTreeMap<usize, Vec<&MatchInfo>> = BTreeMap::new();

    for &(file_idx, ref info) in returned {
        if let Some(prev) = cur_file {
            if prev != file_idx {
                flush_file(prev, files, &shown, &match_line, only_match, multiline, show_line_numbers, out);
                shown.clear();
                match_line.clear();
            }
        }
        cur_file = Some(file_idx);
        let (_, lines) = &files[file_idx];
        let nlines = lines.len();
        // multiline 跨行比對：shown 涵蓋比對的全部行（line_num ..= end_line），再加上 context。
        let lo = info.line_num.saturating_sub(before).max(1);
        let hi = info.end_line.saturating_add(after).min(nlines);
        for l in lo..=hi {
            shown.insert(l);
        }
        match_line.entry(info.line_num).or_default().push(info);
    }
    if let Some(fi) = cur_file {
        flush_file(fi, files, &shown, &match_line, only_match, multiline, show_line_numbers, out);
    }
}

fn flush_file(
    file_idx: usize,
    files: &[(String, Vec<String>)],
    shown: &BTreeSet<usize>,
    match_line: &BTreeMap<usize, Vec<&MatchInfo>>,
    only_match: bool,
    multiline: bool,
    show_line_numbers: bool,
    out: &mut Vec<String>,
) {
    let (label, lines) = &files[file_idx];
    for &l in shown.iter() {
        let line = &lines[l - 1];
        let text = match match_line.get(&l) {
            // multiline 且沒有 -o 時一律印整行；只有 -o（only_match）才印比對片段。
            Some(ms) if !ms.is_empty() && only_match => &ms[0].matched,
            _ => line,
        };
        if show_line_numbers {
            out.push(format!("{}:{}:{}", label, l, text));
        } else {
            out.push(format!("{}:{}", label, text));
        }
    }
}

#[derive(Default)]
struct GrepOutput {
    matches: Vec<String>,
    errors: Vec<String>,
    notes: Vec<String>,
}

impl GrepOutput {
    /// `matches` 一律輸出；`errors`／`notes` 只在非空時輸出。
    fn into_json(self) -> Value {
        let mut obj = json!({ "matches": self.matches });
        if !self.errors.is_empty() {
            obj["errors"] = json!(self.errors);
        }
        if !self.notes.is_empty() {
            obj["notes"] = json!(self.notes);
        }
        obj
    }
}

/// 二進位判定（對齊 ripgrep）：含 NUL 位元組即視為二進位檔，回傳第一個 NUL 的位移。
fn nul_offset(bytes: &[u8]) -> Option<usize> {
    bytes.iter().position(|&b| b == 0)
}

#[cfg(test)]
mod tests;
