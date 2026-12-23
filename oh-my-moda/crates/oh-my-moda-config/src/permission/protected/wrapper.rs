//! 去掉命令前面的變數設定與包裝指令，找出實際執行的指令。

use super::command::{base_name, skip_assignments};
use super::options::{parse, Spec};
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
    Command { name: String, args: &'a [ShellWord], chdir: Option<ShellWord>, in_shell: bool },
    /// 看不出要執行什麼。
    Opaque,
    /// 沒有指令，或只查詢指令（`command -v`）。
    Nothing,
}

/// `NAME=value` 或 `NAME+=value`；名稱必須未加引號。
pub(super) fn is_assignment(word: &ShellWord) -> bool {
    let Some(eq) = word.0.iter().position(|c| c.c == '=') else { return false };
    let name = if eq > 0 && word.0[eq - 1].c == '+' { &word.0[..eq - 1] } else { &word.0[..eq] };
    name.first().is_some_and(|c| !c.c.is_ascii_digit())
        && word.0[..=eq].iter().all(|c| c.bare)
        && name.iter().all(|c| c.c.is_ascii_alphanumeric() || c.c == '_')
}

pub(super) fn unwrap(words: &[ShellWord]) -> Unwrapped<'_> {
    let (mut rest, mut chdir, mut in_shell) = (skip_assignments(words), None, true);
    loop {
        let Some((first, args)) = rest.split_first() else { return Unwrapped::Nothing };
        let name = base_name(&first.text());
        let Some((_, short, long, fixed)) = WRAPPERS.iter().find(|(n, ..)| *n == name) else {
            return Unwrapped::Command { name, args, chdir, in_shell };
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
        chdir = p.value(&[short_chdir, "chdir"]).cloned().or(chdir);
        // `leading` 模式下 operands 是原引數的結尾部分
        rest = &args[args.len() - p.operands.len()..];
        rest = &rest[(*fixed).min(rest.len())..];
        if matches!(name.as_str(), "env" | "sudo") {
            rest = skip_env_values(rest);
        }
    }
}

/// `env`、`sudo` 接受引號內的 `NAME=value`，寬鬆比對。
fn skip_env_values(words: &[ShellWord]) -> &[ShellWord] {
    let n = words.iter().take_while(|w| w.0.first().is_some_and(|c| c.c != '=') && w.text().contains('=')).count();
    &words[n..]
}
