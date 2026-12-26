//! 一個命令實際可能執行的其他命令（FR-153-37、38）：deny、ask、`Edit` 規則與關鍵路徑刪除共用。
//!
//! - 開頭或前綴中展開後可能為空的字詞，shell 會丟掉，執行後面的命令：`$x touch f`。
//! - 名稱或前綴含有以固定文字指定的變數時，換成它的內容：`x=touch; $x f`。
//! - 名稱的其餘部分可能為空，或含大括號時，也列出展開後的命令：`touch$x f`、`{touch,f}`。
//!
//! 只列出與原本不同的寫法；原本的寫法由呼叫端照常判定。

mod definitions;
mod heads;
mod pieces;

pub(crate) use definitions::Definitions;
pub(super) use definitions::rename;
pub(super) use heads::exec_commands;
pub(crate) use heads::Scripts;
pub(super) use pieces::contents;
pub(crate) use pieces::is_name;

use definitions::Values;
use heads::{next_open, Role};
use pieces::{is_list, is_never_empty, may_vanish, pieces, variable, Piece};

use crate::bash_script::{Ch, ShellWord, Simple, Token, FIRST_MARK, UNKNOWN};
use crate::permission::protected::expand::listed;

/// 一個命令最多代換成幾種（FR-153-38）；超過時視為無法解析。
pub(crate) const MAX_COMBINATIONS: usize = 32;
/// 最多處理幾次；每次複製整個命令。
const MAX_ROUNDS: usize = 256;
/// 複製的總長度上限。
const MAX_COPIED: usize = 500_000;
/// 一個字詞展開大括號、代換變數後的總長度上限。
const MAX_EXPANDED: usize = 50_000;

/// 解析後的字詞與它的寫法。
type Word = (ShellWord, Token);

#[derive(Default)]
pub(crate) struct Variants {
    /// 每一種寫法的所有字詞。
    pub lists: Vec<Vec<Word>>,
    /// 太多，沒有全部列出。
    pub gave_up: bool,
}

/// `cmd` 可能執行的其他命令。
pub(crate) fn variants(cmd: &Simple, defs: &Definitions, scripts: Scripts) -> Variants {
    let mut found = Variants::default();
    let tokens = &cmd.written.words;
    let size = |words: &mut dyn Iterator<Item = &Token>| words.map(|w| w.raw.len() + 8).sum::<usize>();
    let max_copied = if scripts == Scripts::Searched { MAX_COPIED / 10 } else { MAX_COPIED };
    let odd = |w: &Token| !w.expansions.is_empty() || w.raw.starts_with('{') || w.raw.contains(crate::bash_script::is_mark);
    if tokens.len() != cmd.words.len() || (defs.is_empty() && !tokens.iter().any(odd)) || next_open(tokens, 0, defs, scripts).is_none() {
        return found;
    }
    let (mut rounds, mut copied) = (0, size(&mut tokens.iter()));
    if copied > max_copied {
        found.gave_up = true;
        return found;
    }
    let words = cmd.words.iter().cloned().zip(tokens.iter().cloned()).collect();
    let mut todo: Vec<(Vec<Word>, usize, bool)> = vec![(words, 0, false)];
    while let Some((words, from, changed)) = todo.pop() {
        rounds += 1;
        copied += size(&mut words.iter().map(|w| &w.1));
        if rounds > MAX_ROUNDS || found.lists.len() > MAX_COMBINATIONS || copied > max_copied {
            found.gave_up = true;
            break;
        }
        let tokens: Vec<Token> = words.iter().map(|w| w.1.clone()).collect();
        let Some((at, role)) = next_open(&tokens, from, defs, scripts) else {
            if changed && !found.lists.contains(&words) {
                found.lists.push(words);
            }
            continue;
        };
        let mut replace = |new: Vec<Word>, len: usize| {
            let rest = words[at + len..].iter().cloned();
            todo.push((words[..at].iter().cloned().chain(new).chain(rest).collect(), at, true));
        };
        if may_vanish(&tokens[at]) {
            // 連續而且看不出內容的，一次略過
            let unknown = |w: &&Token| may_vanish(w) && !uses_known(w, defs);
            let run = if role == Role::Name { tokens[at..].iter().take_while(unknown).count() } else { 1 };
            replace(Vec::new(), run.max(1));
        }
        match substituted(&words[at], role, defs) {
            Some(options) => options.into_iter().for_each(|new| replace(new, 1)),
            None => found.gave_up = true,
        }
        if role == Role::Name {
            let paths: Vec<_> = defs.renamed(&tokens[at].plain).map(|path| vec![literal(path)]).collect();
            paths.into_iter().for_each(|new| replace(new, 1));
        } else {
            todo.push((words, at + 1, changed));
        }
    }
    found
}

/// 所有展開都是變數，而且內容只是一般文字，代換後不會改變命令的結構。
pub(super) fn is_known(token: &Token, defs: &Definitions) -> bool {
    let plain = |text: &String| text.chars().all(|c| c.is_alphanumeric() || " /._-".contains(c));
    // 每一段都要複製變數的內容
    token.expansions.len() <= MAX_COMBINATIONS && token.expansions.iter().all(|e| match variable(e).map(|name| defs.values(name)) {
        Some(Values::Known(values)) => values.iter().flatten().all(plain),
        Some(Values::Unknown | Values::TooMany) | None => false,
    })
}

fn uses_known(token: &Token, defs: &Definitions) -> bool {
    token.expansions.iter().filter_map(|e| variable(e)).any(|name| defs.knows(name))
}

fn literal(text: &str) -> Word {
    let chars = text.chars().map(|c| Ch::new(c, false)).collect();
    (ShellWord(chars), Token { raw: text.to_string(), plain: text.to_string(), expansions: Vec::new() })
}

/// 正在組成的字詞。
#[derive(Default, Clone)]
struct Growing {
    done: Vec<Word>,
    word: Word,
    /// 目前的字詞存在，即使內容是空的。
    exists: bool,
}

impl Growing {
    fn push(&mut self, c: char, bare: bool) {
        self.word.0 .0.push(Ch::new(c, bare));
        match c {
            _ if bare || c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | '=' | ':' | ',') => self.word.1.raw.push(c),
            '\n' => self.word.1.raw.push_str("'\n'"),
            _ => self.word.1.raw.extend(['\\', c]),
        }
        self.word.1.plain.push(c);
        self.exists = true;
    }

    /// 結束目前的字詞；不存在時不留下。
    fn finish(&mut self) {
        let mut word = std::mem::take(&mut self.word);
        if std::mem::take(&mut self.exists) {
            if word.1.raw.is_empty() {
                word.1.raw.push_str("''");
            }
            self.done.push(word);
        }
    }

    /// 變數的內容；沒有加引號時依空白切開，其中的 `~`、`{` 沒有特殊意義。
    fn value(&mut self, fields: &[String], quoted: bool) {
        for (i, field) in fields.iter().enumerate() {
            if i > 0 {
                self.finish();
            }
            self.exists |= quoted;
            for c in field.chars() {
                if !quoted && matches!(c, ' ' | '\t' | '\n') {
                    self.finish();
                } else {
                    self.push(c, !quoted && matches!(c, '*' | '?' | '['));
                }
            }
        }
    }

    fn with(&self, fields: &[String], quoted: bool) -> Self {
        let mut new = self.clone();
        new.value(fields, quoted);
        new
    }

    fn unknown(&mut self, text: &str, quoted: bool, ch: Ch) {
        self.word.0 .0.push(ch);
        let raw = if quoted { format!("\"{text}\"") } else { text.to_string() };
        self.word.1.raw.push_str(&raw);
        self.word.1.plain.push_str(text);
        self.word.1.expansions.push(text.to_string());
        self.exists = true;
    }
}

/// 大括號展開後，一個字詞的內容；`None` 是空的引號，只表示字詞存在。
type Atom = (Option<(String, bool)>, Ch);

/// 代換一個字詞時，哪些展開當成空的。
#[derive(Clone, Copy, PartialEq)]
enum Empty {
    Nothing,
    /// 看不出內容的。
    Unknown,
    /// 看不出內容的，以及這個代號的已知變數：執行到這裡時可能還沒有設定。
    Also(u32),
}

/// `word` 換成內容後的每一種字詞：展開大括號，代換已知的變數；其他展開保留，或當成空的。
/// 沒有變化時是空的，組合太多時回 `None`。
fn substituted(word: &Word, role: Role, defs: &Definitions) -> Option<Vec<Vec<Word>>> {
    let (chars, atoms) = marked(word);
    let split = expand_braces(&word.1, chars)?;
    let mut out = Vec::new();
    let mut resolved = split.len() > 1;
    let known = |a: &Atom| a.0.as_ref().and_then(|(text, _)| variable(text)).is_some_and(|name| defs.knows(name));
    // 只看命令名稱：引數也這樣看時，`D=sub; sh -c "rm -rf $D/*"` 會變成刪除 `/*`。只有一段展開時，`next_open` 已經考慮整個消失
    let several = role == Role::Name && (word.1.expansions.len() > 1 || word.0 .0.len() > word.1.expansions.len());
    let unset = (0..atoms.len()).filter(|i| several && known(&atoms[*i])).map(|i| Empty::Also(FIRST_MARK + i as u32));
    let passes: Vec<Empty> = [Empty::Nothing, Empty::Unknown].into_iter().chain(unset).collect();
    if passes.len() > MAX_COMBINATIONS {
        return None;
    }
    for empty in passes {
        let mut options = vec![Growing::default()];
        let mut dropped = false;
        let mut length = split.iter().map(|w| w.len() + 1).sum::<usize>();
        for chars in &split {
            for ch in chars {
                let Some((expansion, original)) = atom(&atoms, ch) else {
                    options.iter_mut().for_each(|g| g.push(ch.c, ch.bare));
                    continue;
                };
                let Some((text, quoted)) = expansion else {
                    options.iter_mut().for_each(|g| g.exists = true);
                    continue;
                };
                let name = variable(text);
                if empty == Empty::Also(ch.c as u32) {
                    dropped = true;
                    options.iter_mut().for_each(|g| g.exists |= *quoted && !is_list(text));
                    continue;
                }
                match name.map_or(Values::Unknown, |name| defs.values(name)) {
                    Values::TooMany => return None,
                    Values::Unknown if empty != Empty::Nothing && !is_never_empty(text) => {
                        dropped = true;
                        options.iter_mut().for_each(|g| g.exists |= *quoted && !is_list(text));
                    }
                    Values::Unknown => options.iter_mut().for_each(|g| g.unknown(text, *quoted, original.clone())),
                    Values::Known(values) => {
                        resolved = true;
                        let longest = values.iter().map(|v| v.iter().map(|f| f.len() + 1).sum::<usize>()).max().unwrap_or(0);
                        length += longest;
                        let count = options.len() * values.len();
                        if count > MAX_COMBINATIONS || count * length > MAX_EXPANDED {
                            return None;
                        }
                        let fields = |v: &Vec<String>| if *quoted && name == Some("*") { vec![v.join(" ")] } else { v.clone() };
                        let values: Vec<_> = values.iter().map(fields).collect();
                        options = options.iter().flat_map(|g| values.iter().map(move |v| g.with(v, *quoted))).collect();
                    }
                }
            }
            options.iter_mut().for_each(Growing::finish);
        }
        if dropped || (resolved && empty == Empty::Nothing) {
            out.extend(options.into_iter().map(|g| g.done));
        }
    }
    Some(out)
}

/// 各段展開與空的引號改以代號表示，才能與一般文字一起展開大括號。
fn marked(word: &Word) -> (Vec<Ch>, Vec<Atom>) {
    let mut unknown = word.0 .0.iter().filter(|c| c.c == UNKNOWN);
    let (mut chars, mut atoms) = (Vec::new(), Vec::new());
    for piece in pieces(&word.1) {
        let atom = match piece {
            Piece::Text { text, quoted } if !text.is_empty() => {
                chars.extend(text.chars().map(|c| Ch::new(c, !quoted)));
                continue;
            }
            Piece::Text { .. } => (None, Ch::new(UNKNOWN, false)),
            Piece::Expansion { text, quoted } => {
                let ch = unknown.next().cloned().unwrap_or(Ch::new(UNKNOWN, !quoted));
                (Some((text, quoted)), ch)
            }
        };
        // 太多時以同一個代號表示；此時組合也早已超過上限
        let mark = char::from_u32(FIRST_MARK + atoms.len() as u32).unwrap_or(UNKNOWN);
        chars.push(Ch::new(mark, false));
        atoms.push(atom);
    }
    (chars, atoms)
}

fn atom<'a>(atoms: &'a [Atom], ch: &Ch) -> Option<&'a Atom> {
    atoms.get((ch.c as u32).checked_sub(FIRST_MARK)? as usize)
}

/// 大括號展開成的各個字詞；`{a..z}` 維持原樣，太長時回 `None`。
fn expand_braces(token: &Token, chars: Vec<Ch>) -> Option<Vec<Vec<Ch>>> {
    if !token.raw.contains('{') {
        return Some(vec![chars]);
    }
    let words = listed(&ShellWord(chars.clone()))?;
    if words.iter().map(|w| w.0.len() + 1).sum::<usize>() > MAX_EXPANDED {
        return None;
    }
    if words.iter().any(ShellWord::is_unknown) {
        return Some(vec![chars]);
    }
    Some(words.into_iter().rev().map(|w| w.0).collect()) // `listed` 從最後一個開始列出
}

/// 名稱中的展開是空的，或大括號展開之後，會是另一個命令：`{touch,f}`、`touch$x f`。
fn may_change(token: &Token) -> bool {
    has_braces(token) || token.expansions.iter().any(|e| !is_never_empty(e))
}

/// 可能展開成好幾個字詞。
fn has_braces(token: &Token) -> bool {
    token.raw.contains('{') && token.raw.contains(',')
}

#[cfg(test)]
mod tests;
