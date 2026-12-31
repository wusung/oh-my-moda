//! 選項解析。只認列出的選項；看不懂的（含長選項縮寫）一律拒絕。
//!
//! 未加引號的萬用字元只能是檔案引數。它可能展開成好幾個字詞：在選項、選項的值或樣式的位置時，
//! 第二個之後的字詞會變成別的引數，與這裡解析的結果不同。例外是 [`Spec::wild_values`]。

use super::Checked;
use crate::bash_script::ShellWord;

/// 一個命令接受的選項。
#[derive(Debug, Clone, Copy)]
pub(super) struct Spec {
    /// 不取值的短選項。
    pub flags: &'static str,
    /// 取值的短選項；值不是路徑。
    pub values: &'static str,
    /// 值只能緊接在後的短選項。
    pub attached: &'static str,
    /// 值是要讀取的檔案的短選項。
    pub files: &'static str,
    /// `-20` 這類數字選項。
    pub digits: bool,
    /// 不取值，或值可省略而只能以 `=` 連接的長選項。
    pub long: &'static [&'static str],
    /// 必須帶值的長選項：沒有 `=` 時，下一個引數是它的值；值不是路徑。
    pub long_values: &'static [&'static str],
    /// 值是要讀取的檔案的長選項。
    pub long_files: &'static [&'static str],
    /// [`Self::long_values`] 中，`--名稱=` 之後可以有未加引號的萬用字元的選項：不論展開成幾個字詞，都仍是同一個選項（D-271）。
    pub wild_values: &'static [&'static str],
    /// 不是空的：第一個引數是樣式，除非出現其中一個選項。
    pub pattern: &'static [&'static str],
    /// 為真時，必須帶值的長選項只接受 `--名稱=值`；`--名稱 值` 的下一個引數會變成值，git 的 `--format --output=z` 因此會寫檔。
    pub joined: bool,
    /// 為真時，一組短選項（`-pn`）的第一個字母若是旗標，就拒絕：git 會把 `-pn --output=z` 的 `--output=z` 當成值。
    pub single: bool,
    /// 緊接在後的值必須存在（`-Sfoo`）；`-S` 單獨出現時 git 會取下一個引數當成值。
    pub attached_required: &'static str,
}

impl Spec {
    pub const NONE: Spec = Spec {
        flags: "",
        values: "",
        attached: "",
        files: "",
        digits: false,
        long: &[],
        long_values: &[],
        long_files: &[],
        wild_values: &[],
        pattern: &[],
        joined: false,
        single: false,
        attached_required: "",
    };

    /// `text` 以 [`Self::wild_values`] 的 `--名稱=` 開頭；這一段沒有萬用字元，展開後不變。
    pub fn keeps_option(&self, text: &str) -> bool {
        text.strip_prefix("--").and_then(|long| long.split_once('=')).is_some_and(|(name, _)| self.wild_values.contains(&name))
    }
}

#[derive(Debug, Default)]
pub(super) struct Parsed {
    /// 檔案引數；不含 [`Spec::pattern`] 的樣式。
    pub operands: Vec<ShellWord>,
    /// 出現 `--` 時，它之前的 `operands` 個數；之後的引數一律是運算元，不會被當成選項。
    pub dashes: Option<usize>,
    /// 選項的值中要讀取的檔案。
    pub paths: Vec<ShellWord>,
    names: Vec<String>,
}

impl Parsed {
    pub fn has(&self, names: &[&str]) -> bool {
        self.names.iter().any(|n| names.contains(&n.as_str()))
    }
}

pub(super) fn parse(args: &[ShellWord], spec: &Spec) -> Checked<Parsed> {
    let mut p = Parsed::default();
    let mut rest = args.iter();
    while let Some(word) = rest.next() {
        let text = word.text();
        if text == "--" {
            p.dashes = Some(p.operands.len());
            p.operands.extend(rest.cloned());
            break;
        }
        if text == "-" || !text.starts_with('-') {
            p.operands.push(word.clone());
            continue;
        }
        let unknown = || format!("option {text}");
        let keeps = spec.keeps_option(&text);
        if !keeps {
            fixed(word)?;
        }
        if let Some(long) = text.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, _)) => (name, Some(word.from(name.chars().count() + 3))),
                None => (long, None),
            };
            if spec.long_values.contains(&name) || spec.long_files.contains(&name) {
                let value = match value {
                    Some(value) => value,
                    None if spec.joined => return Err(unknown()),
                    None => rest.next().cloned().ok_or_else(unknown)?,
                };
                if !keeps {
                    fixed(&value)?;
                }
                p.paths.extend(spec.long_files.contains(&name).then_some(value));
            } else if !spec.long.contains(&name) {
                return Err(unknown());
            }
            p.names.push(name.to_string());
            continue;
        }
        if spec.digits && text[1..].chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        // single：git 不接受 `-pn` 這種合併寫法，仍把後面的 `--output=z` 當選項處理（實測會寫檔），因此拒絕；`-n5`、`-Sfoo`、`-20` 仍可
        if spec.single && text.chars().count() > 2 && text.chars().nth(1).is_some_and(|c| spec.flags.contains(c)) {
            return Err(unknown());
        }
        for (i, c) in text.chars().enumerate().skip(1) {
            p.names.push(c.to_string());
            if spec.flags.contains(c) {
                continue;
            }
            if spec.attached.contains(c) {
                if spec.attached_required.contains(c) && word.from(i + 1).0.is_empty() {
                    return Err(unknown());
                }
                break;
            }
            if !spec.values.contains(c) && !spec.files.contains(c) {
                return Err(unknown());
            }
            let value = Some(word.from(i + 1)).filter(|v| !v.0.is_empty()).or_else(|| rest.next().cloned()).ok_or_else(unknown)?;
            fixed(&value)?;
            p.paths.extend(spec.files.contains(c).then_some(value));
            break;
        }
    }
    if !spec.pattern.is_empty() && !p.has(spec.pattern) && !p.operands.is_empty() {
        fixed(&p.operands.remove(0))?;
        // 樣式不是運算元，之後的 `--` 位置也跟著前移；`--` 在樣式之前時，它之後的引數不再是明確的路徑（`git grep -- x HEAD` 的 HEAD 仍是版本）
        p.dashes = match p.dashes {
            Some(n) if n > 0 => Some(n - 1),
            _ => None,
        };
    }
    Ok(p)
}

/// 展開後一定是同一個字詞。
fn fixed(word: &ShellWord) -> Checked {
    if word.is_wild() { Err(format!("unquoted wildcard in {}, which is not a file argument", word.text())) } else { Ok(()) }
}

#[cfg(test)]
mod tests;
