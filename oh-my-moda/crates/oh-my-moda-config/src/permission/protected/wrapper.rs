//! 去掉命令前面的變數設定與包裝指令，找出實際執行的指令。

use super::command::{base_name, skip_assignments};
use super::options::{parse, Spec};
use super::vars::Environment;
use crate::bash_script::ShellWord;

/// 包裝指令：（名稱, 取值的短選項, 取值的長選項, 後面固定引數的個數）。
const WRAPPERS: &[(&str, &str, &[&str], usize)] = &[
    ("command", "", &[], 0),
    ("env", "uCSa", &["unset", "chdir", "split-string", "argv0"], 0),
    ("exec", "a", &[], 0),
    ("nice", "n", &["adjustment"], 0),
    ("nohup", "", &[], 0),
    (
        "sudo",
        "CDghpRrTtUu",
        &["chdir", "chroot", "close-from", "command-timeout", "group", "host", "other-user", "prompt", "role", "type", "user"],
        0,
    ),
    ("time", "fo", &["format", "output"], 0),
    ("timeout", "ks", &["kill-after", "signal"], 1),
];

pub(super) enum Unwrapped<'a> {
    /// `in_shell`：由 shell 本身執行，`cd` 會改變目前目錄。
    Command { name: String, args: &'a [ShellWord], chdir: Option<ShellWord>, in_shell: bool, env: Environment },
    /// 看不出要執行什麼。
    Opaque,
    /// 沒有指令，或只查詢指令（`command -v`）。
    Nothing,
}

/// `NAME[索引]=value`、`NAME[索引]+=value` 的名稱；名稱與括號必須未加引號。
pub(super) fn element_name(word: &ShellWord) -> Option<String> {
    let bare = |i: usize, c: char| word.0.get(i).is_some_and(|ch| ch.bare && ch.c == c);
    let open = word.0.iter().position(|c| !(c.bare && (c.c.is_ascii_alphanumeric() || c.c == '_')))?;
    let named = open > 0 && !word.0[0].c.is_ascii_digit() && bare(open, '[');
    let assigned = |i: usize| bare(i, ']') && (bare(i + 1, '=') || (bare(i + 1, '+') && bare(i + 2, '=')));
    (named && (open..word.0.len()).any(assigned)).then(|| word.0[..open].iter().map(|c| c.c).collect())
}

/// `NAME=value`、`NAME+=value` 或陣列元素的指定；名稱必須未加引號。
pub(super) fn is_assignment(word: &ShellWord) -> bool {
    if element_name(word).is_some() {
        return true;
    }
    let Some(eq) = word.0.iter().position(|c| c.c == '=') else { return false };
    let name = if eq > 0 && word.0[eq - 1].c == '+' { &word.0[..eq - 1] } else { &word.0[..eq] };
    name.first().is_some_and(|c| !c.c.is_ascii_digit())
        && word.0[..=eq].iter().all(|c| c.bare)
        && name.iter().all(|c| c.c.is_ascii_alphanumeric() || c.c == '_')
}

pub(super) fn unwrap(words: &[ShellWord]) -> Unwrapped<'_> {
    let (mut rest, mut chdir, mut in_shell) = (skip_assignments(words), None, true);
    let mut env = Environment::new(&words[..words.len() - rest.len()]);
    loop {
        let Some((first, args)) = rest.split_first() else { return Unwrapped::Nothing };
        let name = base_name(&first.text());
        let Some((_, short, long, fixed)) = WRAPPERS.iter().find(|(n, ..)| *n == name) else {
            return Unwrapped::Command { name, args, chdir, in_shell, env };
        };
        let p = parse(args, &Spec { short: *short, attached: "", long: *long }, true);
        if name == "command" && (p.has("v") || p.has("V")) {
            return Unwrapped::Nothing;
        }
        if name == "env" && p.value(&["S", "split-string"]).is_some() {
            return Unwrapped::Opaque;
        }
        in_shell &= matches!(name.as_str(), "command" | "time");
        // `sudo -C` 是另一個選項
        let short_chdir = if name == "sudo" { "D" } else { "C" };
        if let Some(to) = p.value(&[short_chdir, "chdir"]) {
            chdir = Some(from_there(chdir, to));
        }
        rest = &args[args.len() - p.rest..];
        rest = &rest[(*fixed).min(rest.len())..];
        // `time` 是 bash 的關鍵字，後面還可以設定變數
        if name == "time" {
            let values = rest;
            rest = skip_assignments(values);
            env.assigned.extend_from_slice(&values[..values.len() - rest.len()]);
        }
        if name == "exec" && p.has("c") {
            env.clear();
        }
        if matches!(name.as_str(), "env" | "sudo") {
            let ignores = name == "env" && rest.first().is_some_and(|w| w.text() == "-"); // 等同 `env -i`
            if ignores || name == "sudo" || !p.flags.is_empty() || p.value(&["u", "unset"]).is_some() {
                env.clear();
            }
            let values = &rest[usize::from(ignores)..];
            rest = skip_env_values(values);
            env.assigned.extend_from_slice(&values[..values.len() - rest.len()]);
        }
    }
}

/// 先到 `from`，再到 `to`。
fn from_there(from: Option<ShellWord>, to: &ShellWord) -> ShellWord {
    let absolute = to.0.first().is_some_and(|c| c.c == '/' || (c.c == '~' && c.bare));
    let Some(mut path) = from.filter(|_| !absolute) else { return to.clone() };
    path.0.extend(ShellWord::slash().0);
    path.0.extend_from_slice(&to.0);
    path
}

/// `env`、`sudo` 接受引號內的 `NAME=value`，寬鬆比對。
fn skip_env_values(words: &[ShellWord]) -> &[ShellWord] {
    let n = words.iter().take_while(|w| w.0.first().is_some_and(|c| c.c != '=') && w.text().contains('=')).count();
    &words[n..]
}
