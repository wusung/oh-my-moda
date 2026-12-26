//! 由 `find`、`xargs` 執行時才決定的引數（D-194 a06）：靜態看不出是哪個路徑，依可能的內容各判定一次。

use std::path::Path;

use super::expand::tilde;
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

/// `find` 的起點：從第幾個引數開始、有幾個。前面可以有全域選項，包含 macOS 的。
pub(super) fn starts(args: &[&str]) -> (usize, usize) {
    let mut first = 0;
    while let Some(arg) = args.get(first) {
        first += match arg.strip_prefix('-') {
            Some("D") => 2,
            Some("-" | "f") => 1,
            Some(rest) if rest.starts_with('O') || (!rest.is_empty() && rest.chars().all(|c| "EHLPXdsx".contains(c))) => 1,
            _ => break,
        };
    }
    let first = first.min(args.len());
    let is_test = |arg: &str| matches!(arg, "(" | ")" | "!" | ",") || (arg.len() > 1 && arg.starts_with('-'));
    (first, args[first..].iter().take_while(|arg| !is_test(arg)).count())
}

/// `find` 的 `{}` 可能的內容。
pub(super) struct Found<'a> {
    /// 起點；沒有指定時是目前目錄。
    starts: &'a [ShellWord],
    tests: &'a Tests,
    home: Option<&'a Path>,
}

impl<'a> Found<'a> {
    /// `starts` 是起點，`tests` 是動作之前的條件；`home` 是 `~` 代表的目錄。
    pub fn new(starts: &'a [ShellWord], tests: &'a Tests, home: Option<&'a Path>) -> Self {
        Found { starts, tests, home }
    }

    /// `words` 是 `-exec` 執行的命令；回傳 `{}` 換成各種內容之後的命令。沒有 `{}` 時是空的。
    /// `take` 在複製之前扣除長度，回 `false` 時停止，結果是 `None`。
    pub fn commands(&self, words: &[ShellWord], take: &dyn Fn(usize) -> bool) -> Option<Vec<Vec<ShellWord>>> {
        // 每一處都會換成整段內容，一個字詞可以有很多處
        let marks: usize = words.iter().map(|w| w.0.windows(2).filter(|pair| pair[0].c == '{' && pair[1].c == '}').count()).sum();
        if marks == 0 {
            return Some(Vec::new());
        }
        let len: usize = words.iter().map(|w| w.0.len() + 1).sum();
        // 先扣除長度才建立內容
        let mut out = Vec::new();
        let mut add = |size: usize, with: &dyn Fn() -> Vec<Ch>| {
            let fits = take(len + marks * size);
            if fits {
                out.push(all_replaced(words, "{}", &with()));
            }
            fits
        };
        if !add(1, &|| vec![unknown(false)]) {
            return None;
        }
        let here = [ShellWord(vec![Ch::new('.', false)])];
        for start in if self.starts.is_empty() { &here } else { self.starts } {
            let name = start.text();
            // `rm` 拒絕刪除 `.` 與 `..`
            let is_dot = matches!(name.trim_end_matches('/').rsplit('/').next(), Some("." | ".."));
            if !is_dot && !self.tests.exclude(start, self.home) && !add(start.0.len(), &|| start.0.clone()) {
                return None;
            }
            let slash = if name.ends_with('/') { "" } else { "/" };
            let below = || -> Vec<Ch> { start.0.iter().cloned().chain(slash.chars().chain(ITEM.chars()).map(|c| Ch::new(c, false))).collect() };
            if !add(start.0.len() + 2, &below) {
                return None;
            }
        }
        Some(out)
    }
}

/// 後面接一個引數的條件；引數不能當成另一個條件。
const WITH_VALUE: [&str; 35] = [
    "-amin", "-anewer", "-atime", "-cmin", "-cnewer", "-context", "-ctime", "-fls", "-fprint", "-fprint0", "-fstype", "-gid", "-group", "-ilname", "-inum", "-ipath",
    "-iregex", "-iwholename", "-links", "-lname", "-maxdepth", "-mmin", "-mtime", "-newer", "-path", "-perm", "-printf", "-regex", "-regextype", "-samefile", "-size", "-uid",
    "-used", "-user", "-wholename",
];

/// `find` 的條件是否排除起點本身；看不出來時當成沒有排除。依序分段加入，不必每個動作都從頭看。
#[derive(Default)]
pub(super) struct Tests {
    /// `-mindepth` 不是 0；不論寫在哪裡都套用到整個命令，以最後一個為準。
    below: bool,
    /// 不論起點叫什麼都排除。
    excluded: bool,
    /// `-name`、`-iname` 的樣式；`true` 表示不分大小寫。
    names: Vec<(String, bool)>,
    /// 有否定、「或」或 `,`，無法確定；不論在第幾層括號內。
    unsure: bool,
}

/// 超過時不再記錄，當成沒有排除。
const MAX_NAMES: usize = 32;
/// 樣式與名稱的長度上限；檔名最長 255 位元組。
const MAX_NAME: usize = 255;

impl Tests {
    pub fn add(&mut self, tests: &[&str]) {
        let mut rest = tests.iter();
        while let Some(test) = rest.next() {
            match *test {
                "!" | "-not" | "-o" | "-or" | "," => self.unsure = true,
                "-mindepth" => self.below = rest.next().is_some_and(|v| v.chars().any(|c| matches!(c, '1'..='9'))),
                "-type" => self.excluded |= rest.next().is_some_and(|v| !v.contains('d')),
                "-name" | "-iname" => {
                    let value = rest.next().copied().unwrap_or_default();
                    if self.names.len() < MAX_NAMES && value.len() <= MAX_NAME {
                        self.names.push((value.to_string(), *test == "-iname"));
                    }
                }
                "-fprintf" => drop(rest.nth(1)),
                other if WITH_VALUE.contains(&other) || other.starts_with("-newer") => drop(rest.next()),
                _ => {}
            }
        }
    }

    /// `start` 是否一定不符合；`home` 是 `~` 代表的目錄。
    fn exclude(&self, start: &ShellWord, home: Option<&Path>) -> bool {
        if self.below || self.unsure || self.excluded {
            return self.below || !self.unsure;
        }
        let path = tilde(start, home);
        if path.is_unknown() || path.is_wild() || path.0.iter().any(|c| c.bare && c.c == '{') {
            // 名稱含一般文字時，幾乎都是要找起點之下的項目
            return self.names.iter().any(|(name, _)| name.chars().any(|c| !matches!(c, '*' | '?' | '.' | '[' | ']')));
        }
        let text = path.text();
        let name = match text.trim_end_matches('/') {
            "" => "/",
            text => text.rsplit('/').next().unwrap_or_default(),
        };
        name.len() <= MAX_NAME && self.names.iter().any(|(pattern, any_case)| {
            let fold = |s: &str| if *any_case { s.to_lowercase() } else { s.to_string() };
            !may_match(&fold(pattern), &fold(name))
        })
    }
}

/// `find` 的樣式是否可能符合 `name`；`[`、反斜線之後不判斷，當成可能。
fn may_match(pattern: &str, name: &str) -> bool {
    let (pattern, name): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    let mut ends = vec![false; name.len() + 1];
    ends[0] = true;
    for c in pattern {
        match c {
            '[' | '\\' => return ends.contains(&true),
            '*' => {
                let first = ends.iter().position(|e| *e).unwrap_or(ends.len());
                ends[first..].fill(true);
            }
            _ => {
                for i in (0..name.len()).rev() {
                    ends[i + 1] = ends[i] && (c == '?' || c == name[i]);
                }
                ends[0] = false;
            }
        }
    }
    ends[name.len()]
}

/// `xargs` 執行的命令：`-I` 的代號換成看不出的內容；沒有代號時，內容接在最後，個數不定。
pub(super) fn from_xargs(words: &[ShellWord], replace: Option<&str>) -> Vec<ShellWord> {
    match replace {
        Some(mark) if !mark.is_empty() => all_replaced(words, mark, &[unknown(false)]),
        _ => words.iter().cloned().chain([ShellWord(vec![unknown(true)])]).collect(),
    }
}
