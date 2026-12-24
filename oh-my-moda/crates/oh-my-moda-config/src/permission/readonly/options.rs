//! 選項解析。只認列出的選項；看不懂的（含長選項縮寫）一律拒絕。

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
    /// 不取值，或值以 `=` 連接的長選項。
    pub long: &'static [&'static str],
    /// 取值的長選項；值不是路徑。
    pub long_values: &'static [&'static str],
    /// 值是要讀取的檔案的長選項。
    pub long_files: &'static [&'static str],
}

impl Spec {
    pub const NONE: Spec =
        Spec { flags: "", values: "", attached: "", files: "", digits: false, long: &[], long_values: &[], long_files: &[] };
}

#[derive(Debug, Default)]
pub(super) struct Parsed {
    pub operands: Vec<ShellWord>,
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
            p.operands.extend(rest.cloned());
            break;
        }
        if text == "-" || !text.starts_with('-') {
            p.operands.push(word.clone());
            continue;
        }
        let unknown = || format!("option {text}");
        if let Some(long) = text.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, _)) => (name, Some(word.from(name.chars().count() + 3))),
                None => (long, None),
            };
            if spec.long_values.contains(&name) || spec.long_files.contains(&name) {
                let value = value.or_else(|| rest.next().cloned()).ok_or_else(unknown)?;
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
        for (i, c) in text.chars().enumerate().skip(1) {
            p.names.push(c.to_string());
            if spec.flags.contains(c) {
                continue;
            }
            if spec.attached.contains(c) {
                break;
            }
            if !spec.values.contains(c) && !spec.files.contains(c) {
                return Err(unknown());
            }
            let value = Some(word.from(i + 1)).filter(|v| !v.0.is_empty()).or_else(|| rest.next().cloned()).ok_or_else(unknown)?;
            p.paths.extend(spec.files.contains(c).then_some(value));
            break;
        }
    }
    Ok(p)
}
