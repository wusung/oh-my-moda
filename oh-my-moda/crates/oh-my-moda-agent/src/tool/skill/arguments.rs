//! 技能內文的參數展開（FR-291-11），規則依 Claude Code 官方文件：
//!
//! - `$ARGUMENTS`：完整參數字串；`$ARGUMENTS[N]`、`$N`：第 N 個參數（從 0 起，支援引號）。
//! - frontmatter `arguments` 宣告的名稱：`$issue` 等同它的順序對應的 `$N`（FR-302-09）。
//! - `${CLAUDE_SKILL_DIR}` 等變數（FR-302-08）；其他 `$名稱` 原樣保留。
//! - 沒有對應參數的索引占位符原樣保留；`\$` 可跳脫占位符。
//! - 有參數但沒有任何占位符收到參數時，在末尾附加 `ARGUMENTS: <args>`。
//! - 單次掃描：參數值與變數值中的 `$1` 等文字不再展開。

mod slot;

pub(super) use slot::Names;
use slot::Slot;

const ALL: &str = "$ARGUMENTS";

/// 依序展開技能內文的各段；各段共用「參數是否用過」的判斷。
pub(super) struct Expander<'a> {
    args: &'a str,
    words: Vec<String>,
    names: Names<'a>,
    used: bool,
}

impl<'a> Expander<'a> {
    pub(super) fn new(args: &'a str, names: Names<'a>) -> Self {
        Self { args, words: split_words(args), names, used: false }
    }

    pub(super) fn expand(&mut self, text: &str) -> String {
        let mut out = String::with_capacity(text.len() + self.args.len());
        let mut rest = text;
        while let Some(pos) = rest.find('$') {
            let (before, token) = rest.split_at(pos);
            out.push_str(before);
            let Some((len, slot)) = slot::find(token, self.names) else {
                out.push('$');
                rest = &token[1..];
                continue;
            };
            let backslashes = before.len() - before.trim_end_matches('\\').len();
            let value = match slot {
                Slot::All => Some(self.args),
                Slot::Index(i) => self.words.get(i).map(String::as_str),
                Slot::Variable(value) => Some(value),
            };
            if backslashes == 1 {
                out.pop();
                out.push_str(&token[..len]);
            } else if let Some(value) = value {
                out.push_str(value);
                self.used |= !matches!(slot, Slot::Variable(_));
            } else {
                out.push_str(&token[..len]);
            }
            rest = &token[len..];
        }
        out.push_str(rest);
        out
    }

    /// 有參數但沒有任何占位符收到參數時，要附加在最後的文字。
    pub(super) fn unused_arguments(&self) -> Option<String> {
        (!self.used && !self.args.is_empty()).then(|| format!("\n\nARGUMENTS: {}", self.args))
    }
}

/// `s` 開頭的占位符：(長度, 索引；`None`＝全部參數)。
fn placeholder(s: &str) -> Option<(usize, Option<usize>)> {
    if let Some(rest) = s.strip_prefix(ALL) {
        let indexed = rest.strip_prefix('[').and_then(|r| r.split_once(']')).and_then(|(n, _)| {
            let digits = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
            digits.then(|| n.parse().ok().map(|i| (ALL.len() + n.len() + 2, Some(i)))).flatten()
        });
        return Some(indexed.unwrap_or((ALL.len(), None)));
    }
    let digits = s[1..].bytes().take_while(u8::is_ascii_digit).count();
    let next = s[1 + digits..].chars().next();
    if digits == 0 || next.is_some_and(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    s[1..1 + digits].parse().ok().map(|i| (1 + digits, Some(i)))
}

/// 依 shell 引號規則切分；引號未閉合時視為到結尾。
fn split_words(args: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current: Option<String> = None;
    let mut quote: Option<char> = None;
    let mut chars = args.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '\'' | '"') => {
                quote = Some(c);
                current.get_or_insert_default();
            }
            (None | Some('"'), '\\') => current.get_or_insert_default().push(chars.next().unwrap_or('\\')),
            (None, c) if c.is_whitespace() => words.extend(current.take()),
            (_, c) => current.get_or_insert_default().push(c),
        }
    }
    words.extend(current);
    words
}

#[cfg(test)]
mod tests;
