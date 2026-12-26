//! 由 `find`、`xargs` 執行時才決定的引數（D-194 a06）：靜態看不出是哪個路徑，依可能的內容各判定一次。

use crate::bash_script::{Ch, Form, ShellWord, Source, UNKNOWN};

/// 看不出內容的變數；可能是空的，與沒有設定的變數同樣從嚴。
fn unknown(bare: bool) -> Ch {
    Ch { c: UNKNOWN, bare, source: Some(Source::Variable { name: String::new(), form: Form::Plain }) }
}

/// 代表起點之下某個項目的名稱；不能含 `{}`，否則會再被代換。
const ITEM: &str = "…";

/// `word` 中每個 `mark` 換成 `with`。
fn replaced(word: &ShellWord, mark: &str, with: &[Ch]) -> ShellWord {
    let mark: Vec<char> = mark.chars().collect();
    let (mut out, mut at) = (Vec::with_capacity(word.0.len()), 0);
    while at < word.0.len() {
        let rest = &word.0[at..];
        if rest.len() >= mark.len() && rest.iter().zip(&mark).all(|(ch, c)| ch.c == *c) {
            out.extend_from_slice(with);
            at += mark.len();
        } else {
            out.push(rest[0].clone());
            at += 1;
        }
    }
    ShellWord(out)
}

fn all_replaced(words: &[ShellWord], mark: &str, with: &[Ch]) -> Vec<ShellWord> {
    words.iter().map(|w| replaced(w, mark, with)).collect()
}

/// `find` 的 `{}` 可能的內容。
pub(super) struct Found<'a> {
    /// 起點；沒有指定時是目前目錄。
    starts: &'a [ShellWord],
    /// 起點本身也可能執行。
    includes_start: bool,
}

impl<'a> Found<'a> {
    /// `starts` 是起點，`tests` 是動作之前的條件。
    pub fn new(starts: &'a [ShellWord], tests: &Tests) -> Self {
        Found { starts, includes_start: !tests.exclude_start() }
    }

    /// `words` 是 `-exec` 執行的命令；回傳 `{}` 換成各種內容之後的命令。沒有 `{}` 時是空的。
    /// `take` 在複製之前扣除長度，回 `false` 時停止，結果是 `None`。
    pub fn commands(&self, words: &[ShellWord], take: &dyn Fn(usize) -> bool) -> Option<Vec<Vec<ShellWord>>> {
        // 每一處都會換成整段內容，一個字詞可以有很多處
        let marks: usize = words.iter().map(|w| w.0.windows(2).filter(|pair| pair[0].c == '{' && pair[1].c == '}').count()).sum();
        if marks == 0 {
            return Some(Vec::new());
        }
        let mut contents = vec![vec![unknown(false)]];
        let here = [ShellWord(vec![Ch::new('.', false)])];
        for start in if self.starts.is_empty() { &here } else { self.starts } {
            let name = start.text();
            // `rm` 拒絕刪除 `.` 與 `..`
            if self.includes_start && !matches!(name.trim_end_matches('/').rsplit('/').next(), Some("." | "..")) {
                contents.push(start.0.clone());
            }
            let slash = if name.ends_with('/') { "" } else { "/" };
            contents.push(start.0.iter().cloned().chain(slash.chars().chain(ITEM.chars()).map(|c| Ch::new(c, false))).collect());
        }
        let len: usize = words.iter().map(|w| w.0.len() + 1).sum();
        let fits = |with: &Vec<Ch>| take(len + marks * with.len());
        contents.iter().map(|with| fits(with).then(|| all_replaced(words, "{}", with))).collect()
    }
}

/// `find` 的條件是否排除起點本身；看不出來時當成沒有排除。依序分段加入，不必每個動作都從頭看。
#[derive(Default)]
pub(super) struct Tests {
    depth: usize,
    excluded: bool,
    /// 有否定或「或」，無法確定。
    unsure: bool,
}

impl Tests {
    pub fn add(&mut self, tests: &[&str]) {
        for (i, test) in tests.iter().enumerate() {
            let value = tests.get(i + 1).copied().unwrap_or_default();
            match *test {
                "(" => self.depth += 1,
                ")" => self.depth = self.depth.saturating_sub(1),
                "!" | "-not" => self.unsure = true,
                "-o" | "-or" | "," if self.depth == 0 => self.unsure = true,
                "-mindepth" => self.excluded |= value.chars().any(|c| matches!(c, '1'..='9')),
                "-name" | "-iname" => self.excluded |= value.chars().any(|c| !matches!(c, '*' | '?' | '.' | '[' | ']')),
                "-type" => self.excluded |= !value.contains('d'),
                _ => {}
            }
        }
    }

    fn exclude_start(&self) -> bool {
        self.excluded && !self.unsure
    }
}

/// `xargs` 執行的命令：`-I` 的代號換成看不出的內容；沒有代號時，內容接在最後，個數不定。
pub(super) fn from_xargs(words: &[ShellWord], replace: Option<&str>) -> Vec<ShellWord> {
    match replace {
        Some(mark) if !mark.is_empty() => all_replaced(words, mark, &[unknown(false)]),
        _ => words.iter().cloned().chain([ShellWord(vec![unknown(true)])]).collect(),
    }
}
