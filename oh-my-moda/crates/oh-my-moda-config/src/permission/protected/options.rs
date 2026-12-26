//! 命令列選項：取出引數，略過選項的值（GNU 語法，選項可放在引數之後）。

use crate::bash_script::ShellWord;

/// 一個指令中需要另外取值的選項。
pub(in crate::permission) struct Spec {
    /// 取值的短選項。
    pub short: &'static str,
    /// 值只能緊接在後的短選項（`sed -iSUFFIX`）。
    pub attached: &'static str,
    /// 取值的長選項（不含 `--`）；命令列可用縮寫。
    pub long: &'static [&'static str],
}

#[derive(Default)]
pub(in crate::permission) struct Parsed {
    pub operands: Vec<ShellWord>,
    /// `leading` 時從第一個引數起還有幾個字詞；不複製到 `operands`，包裝指令層層相接時才不會成平方。
    pub rest: usize,
    /// 取值的選項：短選項以單一字元、長選項以完整名稱表示。
    pub values: Vec<(String, ShellWord)>,
    /// 不取值的選項，內容為命令列上的名稱。
    pub flags: Vec<String>,
}

impl Parsed {
    pub fn value(&self, names: &[&str]) -> Option<&ShellWord> {
        self.values.iter().find(|(n, _)| names.contains(&n.as_str())).map(|(_, v)| v)
    }

    /// 這些選項的每一個值（選項可重複）。
    pub fn values_of<'a>(&'a self, names: &'a [&str]) -> impl Iterator<Item = &'a ShellWord> {
        self.values.iter().filter(|(n, _)| names.contains(&n.as_str())).map(|(_, v)| v)
    }

    pub fn has(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }
}

/// 解析 `words`（不含指令名稱）。`leading` 時遇到第一個引數就停止，只記下 `rest`。
pub(in crate::permission) fn parse(words: &[ShellWord], spec: &Spec, leading: bool) -> Parsed {
    let mut p = Parsed::default();
    let mut it = words.iter();
    while let Some(word) = it.next() {
        let text = word.text();
        if text == "--" {
            if leading {
                p.rest = it.len();
            } else {
                p.operands.extend(it.cloned());
            }
            break;
        }
        if !text.starts_with('-') || text == "-" {
            if leading {
                p.rest = it.len() + 1;
                break;
            }
            p.operands.push(word.clone());
            continue;
        }
        if let Some(long) = text.strip_prefix("--") {
            let (name, value) = match long.find('=') {
                Some(i) => (&long[..i], Some(word.from(long[..i].chars().count() + 3))),
                None => (long, None),
            };
            match spec.long.iter().find(|full| full.starts_with(name)) {
                Some(full) => p.values.extend(value.or_else(|| it.next().cloned()).map(|v| (full.to_string(), v))),
                None => p.flags.push(name.to_string()),
            }
            continue;
        }
        for (i, c) in text.chars().enumerate().skip(1) {
            if spec.short.contains(c) {
                let rest = word.from(i + 1);
                let value = if rest.0.is_empty() { it.next().cloned() } else { Some(rest) };
                p.values.extend(value.map(|v| (c.to_string(), v)));
                break;
            }
            p.flags.push(c.to_string());
            if spec.attached.contains(c) {
                break;
            }
        }
    }
    p
}
