//! 切段：各種 shell 解讀、每一段的文字、語法是否完整，以及無法解析時的粗略切段。

use crate::permission::protected::bash_only::substitute;
use crate::bash_script::{parse_as, Broken, Dialect, Heading, Item, Op, Simple, Token};

/// 命令的一種解讀。
pub(super) struct Reading {
    pub items: Vec<Item>,
    pub parsed: Result<(), Broken>,
}

/// 命令可能的解讀；第一個是 bash 對原文的解讀。
///
/// - dash 把 `$'…'` 當成 `$` 加單引號字串，結尾的位置可能不同。
/// - 反斜線加換行會先被去掉，`"$\⏎(cmd)"` 因此是命令替換，解析器沒有處理。
pub(super) fn readings(command: &str) -> Vec<Reading> {
    let joined = command.contains("\\\n").then(|| command.replace("\\\n", ""));
    let mut out = Vec::new();
    for text in std::iter::once(command).chain(joined.as_deref()) {
        let dialects = [Dialect::Bash, Dialect::Dash];
        for dialect in dialects.into_iter().filter(|d| *d == Dialect::Bash || text.contains("$'")) {
            let (mut items, parsed) = parse_as(text, dialect);
            // bash 5.3 的 `${ 命令; }`、`${| 命令; }`
            let parsed = if substitute(&mut items) { parsed } else { Err(Broken) };
            out.push(Reading { items, parsed });
        }
    }
    out
}

pub(super) fn join<'a>(words: impl IntoIterator<Item = &'a str>) -> String {
    let mut out = String::with_capacity(32);
    for (i, word) in words.into_iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// 從第 `from` 個字詞開始的原文，含重新導向；字詞之間只留一個空白。
pub(super) fn text_from(cmd: &Simple, from: usize) -> String {
    let words = &cmd.written.words;
    let mut redirects = cmd.written.redirects.iter().skip_while(|r| r.at < from).peekable();
    let mut parts = Vec::new();
    for i in from..=words.len() {
        while let Some(redirect) = redirects.next_if(|r| r.at <= i) {
            parts.push(redirect.raw.as_str());
        }
        parts.extend(words.get(i).map(|w| w.raw.as_str()));
    }
    join(parts)
}

/// `NAME=value`、`NAME+=value`、`NAME[i]=value` 的名稱與值；名稱不可加引號。
pub(super) fn assignment(raw: &str) -> Option<(&str, &str)> {
    let (left, value) = raw.split_once('=')?;
    let end = left.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(left.len());
    let (name, rest) = left.split_at(end);
    let index = rest.strip_suffix('+').unwrap_or(rest);
    let indexed = index.starts_with('[') && index.ends_with(']');
    let named = !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit());
    (named && (index.is_empty() || indexed)).then_some((left, value))
}

/// 去掉目錄的名稱。
pub(super) fn base_name(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

/// 運算子前後都有命令，而且複合命令都有結尾。解析器只管切段，不檢查這些。
pub(super) fn is_complete(items: &[Item]) -> bool {
    let (mut has_command, mut wanted, mut depth) = (false, false, 0usize);
    for item in items {
        match item {
            Item::Command(cmd) => {
                if !cmd.subs.iter().all(|s| is_complete(s)) {
                    return false;
                }
                if cmd.written.heading != Some(Heading::Heredoc) {
                    (has_command, wanted) = (true, false);
                }
            }
            Item::Group(inner) => {
                if !is_complete(inner) {
                    return false;
                }
                (has_command, wanted) = (true, false);
            }
            Item::Op(Op::And | Op::Or | Op::Pipe) => {
                if !has_command {
                    return false;
                }
                (has_command, wanted) = (false, true);
            }
            Item::Op(Op::Seq | Op::Background) => {
                if wanted {
                    return false;
                }
                has_command = false;
            }
            Item::Open | Item::Brace => {
                depth += 1;
                (has_command, wanted) = (false, false);
            }
            Item::Branch => (has_command, wanted) = (false, false),
            Item::Close => {
                depth = depth.saturating_sub(1);
                (has_command, wanted) = (true, false);
            }
            Item::Coproc | Item::Function => (has_command, wanted) = (true, false),
        }
    }
    !wanted && depth == 0
}

/// 不理會引號，依分隔符號切開（FR-153-32）；每一段是去掉保留字後的字詞。
pub(super) fn rough(command: &str) -> impl Iterator<Item = Vec<Token>> + '_ {
    const KEYWORDS: [&str; 10] = ["!", "if", "then", "elif", "else", "while", "until", "do", "time", "coproc"];
    command.split([';', '&', '|', '\n', '(', ')', '`', '{', '}']).filter_map(|part| {
        let words = part.split_whitespace().skip_while(|w| KEYWORDS.contains(w));
        let words: Vec<Token> = words.map(|w| Token { raw: w.to_string(), plain: unquoted(w), expansions: Vec::new() }).collect();
        (!words.is_empty()).then_some(words)
    })
}

/// 去掉所有引號與反斜線，不理會它們是否成對。
pub(super) fn unquoted(text: &str) -> String {
    text.chars().filter(|c| !matches!(c, '\'' | '"' | '\\')).collect()
}
