//! 不看位置的掃描（D-225 修正輪 4）：文字可以先存放再計算，所以引號、here-doc 內文、註解與另一個替換內的
//! 命令替換都要找出來。只用於限制，不能用來放行。

use super::leading::indexes;
use super::reading::{Dialect, Syntax};
use super::word::Subs;
use super::{Broken, End, Item, Parser, ShellWord};

/// [`scan`] 的結果。
#[derive(Debug, Default)]
pub struct Scan {
    /// 各個命令替換的內容。
    pub subs: Subs,
    /// 解析不了的片段；其中的命令可能沒有全部列在 `subs`。
    pub broken: Vec<String>,
    /// 解析總量超過上限，沒有掃描完。
    pub gave_up: bool,
}

/// 從 `text` 的每一個 `$(`、`${ `、`${|`、反引號、`<(`、`>(` 開始各解析一次，不理會它在哪裡。
/// 去掉一層或多層反斜線之後的文字也一樣。`work` 是剩下可以解析的字元數。
pub fn scan(text: &str, work: &mut usize) -> Scan {
    let mut found = Scan::default();
    for layer in layers(text) {
        let mut first = 0..0;
        for (i, indexes) in indexes(&layer).iter().enumerate() {
            let from = found.subs.len();
            every_start(&layer, Syntax { dialect: Dialect::Bash, indexes: *indexes }, work, &mut found);
            if i == 0 {
                first = from..found.subs.len();
            } else if found.subs[from..] == found.subs[first.clone()] {
                found.subs.truncate(from); // 與第一種讀法相同
            }
        }
    }
    found
}

/// 看不懂的文字中可能的命令：從開頭與每一個分隔符號之後各解析一個命令，不理會引號。
/// shell 不論怎麼切開，命令都從其中一處開始。`work` 用完時不完整。
pub fn first_commands(text: &str, work: &mut usize) -> Vec<Vec<Item>> {
    const SEPARATORS: &str = ";&|\n(){`";
    let mut parser = Parser::new(text, 0, Dialect::Bash.into());
    let mut found = Vec::new();
    for start in 0..parser.chars.len() {
        if start > 0 && !SEPARATORS.contains(parser.chars[start - 1]) {
            continue;
        }
        if *work == 0 {
            break;
        }
        parser.restart(start);
        let mut items = Vec::new();
        if parser.script(&mut items, End::First).is_err() {
            // `mm`'}`：後半看不懂時，只看到下一個分隔符號為止
            let rest = &parser.chars[start..];
            let part: String = rest.iter().take_while(|c| !SEPARATORS.contains(**c)).collect();
            let mut short = Vec::new();
            let _ = Parser::new(&part, 0, Dialect::Bash.into()).script(&mut short, End::First);
            if !short.is_empty() && !found.contains(&short) {
                found.push(short);
            }
        }
        *work = work.saturating_sub(parser.pos.saturating_sub(start) + parser.counted + 1);
        if !items.is_empty() && !found.contains(&items) {
            found.push(items);
        }
    }
    found
}

/// here-doc 的內文，不理會 `<<` 在哪裡；分隔字對不上時到結尾為止。
pub fn heredoc_bodies(text: &str, work: &mut usize) -> Vec<String> {
    let mut found = Vec::new();
    for layer in layers(text) {
        for (at, _) in layer.match_indices("<<") {
            let after = layer[at + 2..].trim_start_matches(['-', ' ', '\t']);
            let end: String = after.split(|c: char| c.is_whitespace() || ";&|<>()`".contains(c)).next().unwrap_or_default().to_string();
            let end: String = end.chars().filter(|c| !matches!(c, '\'' | '"' | '\\')).collect();
            let Some((_, rest)) = after.split_once('\n').filter(|_| !end.is_empty() && !after.starts_with('<')) else { continue };
            let lines = rest.lines().take_while(|line| line.trim_start_matches('\t') != end);
            let body = lines.collect::<Vec<_>>().join("\n");
            if *work < body.len() {
                *work = 0;
                return found;
            }
            *work -= body.len();
            if !body.is_empty() && !found.contains(&body) {
                found.push(body);
            }
        }
    }
    found
}

/// 原文，以及逐層去掉反斜線之後的文字。反引號內不處理 `\"`，雙引號內會，兩種都列。
fn layers(text: &str) -> Vec<String> {
    let mut out = vec![text.to_string()];
    for special in ["$`\\\n", "$`\\\n\""] {
        let mut last = text.to_string();
        loop {
            let next = unescaped(&last, special);
            if next == last {
                break;
            }
            if !out.contains(&next) {
                out.push(next.clone());
            }
            last = next;
        }
    }
    out
}

/// 去掉一層反斜線：`special` 中的字元前面的，與行尾的。
fn unescaped(text: &str, special: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.next_if(|next| c == '\\' && special.contains(*next)) {
            Some('\n') => {}
            Some(next) => out.push(next),
            None => out.push(c),
        }
    }
    out
}

fn every_start(text: &str, syntax: Syntax, work: &mut usize, found: &mut Scan) {
    let mut parser = Parser::new(text, 0, syntax);
    let mut unfinished = false;
    for start in 0..parser.chars.len() {
        parser.pos = start;
        let c = parser.chars[start];
        let starts = match c {
            '$' => parser.at(1) == Some('(') || parser.at_brace_substitution(),
            '<' | '>' => parser.at(1) == Some('('),
            // 分不清楚開頭與結尾，每一個都當成開頭；後面沒有另一個時不是命令替換
            '`' => true,
            _ => false,
        };
        if !starts {
            continue;
        }
        if *work == 0 {
            found.gave_up = true;
            return;
        }
        parser.restart(start);
        let done = parser.start(c, &mut found.subs);
        *work = work.saturating_sub(parser.pos.min(parser.chars.len()).saturating_sub(start) + parser.counted + 1);
        if done.is_ok() || (c == '`' && parser.pos >= parser.chars.len()) {
            continue;
        }
        if c == '`' {
            found.broken.push(parser.text_since(start + 1));
        } else if !std::mem::replace(&mut unfinished, true) {
            // 後面的片段都包含在第一個之內
            found.broken.push(parser.chars[start..].iter().collect());
        }
    }
}

impl Parser {
    fn restart(&mut self, at: usize) {
        (self.pos, self.nest, self.heredoc_work, self.counted) = (at, 0, 0, 0);
        self.heredocs.clear();
        self.marks.clear();
    }

    fn start(&mut self, c: char, subs: &mut Subs) -> Result<(), Broken> {
        let mut ignored = ShellWord::default();
        match c {
            '$' => self.dollar(&mut ignored, subs, true),
            '`' => self.backquote(&mut ignored, subs),
            _ => {
                self.pos += 2;
                self.substitution(subs, End::Paren)
            }
        }
    }
}

#[cfg(test)]
mod tests;
