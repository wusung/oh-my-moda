//! D-220：以真正的 bash 核對。隨機組合的命令只要執行了替身 `touch`，deny `Bash(touch *)` 就必須擋下（拒絕或詢問）。
//!
//! 替身只在暫存目錄寫一行記錄；產生器只用 `echo`、`true`、`find`、`xargs`、`env`、`timeout`，不含刪除命令。
#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use oh_my_moda_config::permission_rules::{evaluate_rules, RuleDecision};

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % sides
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.roll(items.len())]
    }
}

/// 命令前的變數設定。
const SETTINGS: [&str; 14] = [
    "", "", "", "x=; ", "x=touch; ", "x=tou; y=ch; ", "y=touch; x=$y; ", "x='env touch'; ", "export x=touch; ", "x=echo; x=touch; ", "x=sh; y=-c; ", "x=' '; ",
    "set -- ; ", "a=(); ",
];
/// 可能消失的字詞，與看起來像但會留下的字詞。
const WORDS: [&str; 28] = [
    "$x", "${x}", "$y", "$x$y", "\"$@\"", "$@", "$*", "\"$*\"", "\"$x\"", "$x\"\"", "{,}", "{,,}", "{,}$x", "$(true)", "`true`", "\"$(true)\"", "\"${a[@]}\"",
    "\"${a[*]}\"", "\"${@:1}\"", "\"$@$x\"", "\"${!q@}\"", "$''", "${q:+a}", "${ :; }", "${x}\"$@\"", "\"$@\"$x", "{$x,}", "$x{,}",
];
const PREFIXES: [&str; 12] =
    ["env", "env -u Q", "timeout 5", "timeout -k 1 5", "nice -n 1", "nohup", "command", "A=1", "!", "env B=1", "exec", "time"];

fn command(dice: &mut Dice, depth: usize) -> String {
    let mut words: Vec<String> = Vec::new();
    for _ in 0..dice.roll(4) {
        let word = if dice.roll(2) == 0 { dice.pick(&WORDS) } else { dice.pick(&PREFIXES) };
        // 選項之間也插入可能消失的字詞
        // uutils 的 `nice -n ''` 會略過空的值（GNU 版報錯），因此不接在 `-n` 之後
        words.extend(word.split(' ').flat_map(|part| [part.to_string(), if part != "-n" && dice.roll(6) == 0 { dice.pick(&WORDS).to_string() } else { String::new() }]));
    }
    let gap = |dice: &mut Dice| if dice.roll(4) == 0 { dice.pick(&WORDS) } else { "" };
    let last = match dice.roll(if depth == 0 { 4 } else { 12 }) {
        0 => "touch f".to_string(),
        1 => "'touch' f".to_string(),
        2 => format!("{} f", dice.pick(&WORDS)),
        3 => format!("{}ch f", dice.pick(&["${x}", "\"$x\"", "tou"])),
        kind => {
            let inner = command(dice, depth - 1);
            let single = format!("'{}'", inner.replace('\'', "'\\''"));
            let double = format!("\"{}\"", inner.replace(['\\', '"', '`'], ""));
            let quoted = if dice.roll(3) == 0 { double } else { single };
            match kind {
                4 => format!("bash {} -c {} {quoted}", gap(dice), gap(dice)),
                5 => format!("sh -c {quoted} _ touch f"),
                6 => format!("eval {} {quoted}", gap(dice)),
                7 => format!("find . -maxdepth 0 -exec {} \\;", inner.replace([';', '!'], "")),
                8 => format!("trap {quoted} EXIT"),
                9 => format!("bash <<< {quoted}"),
                10 => format!("echo $({inner})"),
                _ => format!("echo a | xargs {}", inner.replace([';', '!'], "")),
            }
        }
    };
    words.push(last);
    format!("{}{}", dice.pick(&SETTINGS), words.join(" "))
}

/// 真正的 bash 是否執行了替身。
fn runs(dir: &Path, command: &str) -> bool {
    let log = dir.join("ran");
    let _ = std::fs::remove_file(&log);
    let path = format!("{}:/usr/bin:/bin", dir.join("bin").display());
    let mut shell = Command::new("timeout");
    shell.args(["5", "bash", "-c", command]).env_clear().env("PATH", path).env("HOME", dir).env("RAN", &log).current_dir(dir.join("work"));
    let _ = shell.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    log.exists()
}

fn sandbox() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("bin")).unwrap();
    std::fs::create_dir_all(dir.path().join("work")).unwrap();
    // 由核心啟動時才有 `-e`；`bash touch` 是把檔案當成腳本讀，不算執行 `touch`
    let fake = dir.path().join("bin/touch");
    std::fs::write(&fake, "#!/bin/sh -e\ncase $- in *e*) echo ran >> \"$RAN\" ;; esac\n").unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

fn blocked(command: &str) -> bool {
    let list = |rule: &str| vec![rule.to_string()];
    let decision = evaluate_rules(&list("Bash"), &[], &list("Bash(touch *)"), "Bash", Some(command));
    matches!(decision, RuleDecision::Deny(_) | RuleDecision::Ask(_))
}

fn whatever_runs_is_blocked(seed: u64) {
    let dir = sandbox();
    let mut dice = Dice(seed);
    let rounds = std::env::var("D220_ROUNDS").ok().and_then(|n| n.parse().ok()).unwrap_or(400);
    let (mut ran, mut strict, mut missed) = (0, 0, Vec::new());
    for _ in 0..rounds {
        let command = command(&mut dice, 2);
        match (runs(dir.path(), &command), blocked(&command)) {
            (true, true) => ran += 1,
            (true, false) => missed.push(command),
            (false, true) => strict += 1,
            (false, false) => {}
        }
    }
    println!("執行而且擋下 {ran}、沒有執行但擋下 {strict}、共 {rounds}");
    missed.sort_by_key(String::len);
    missed.truncate(20);
    assert!(missed.is_empty(), "bash 會執行 touch，但沒有擋下：{missed:#?}");
    assert!(ran * 10 > rounds, "執行的太少，比對沒有意義：{ran}");
}

#[test]
fn seed_1() {
    whatever_runs_is_blocked(220);
}

#[test]
fn seed_2() {
    whatever_runs_is_blocked(20_261_226);
}

#[test]
fn seed_3() {
    whatever_runs_is_blocked(153_037);
}

/// 沒有擋下的寫法，bash 也確實不執行。
#[test]
fn words_that_stay_are_not_skipped() {
    let dir = sandbox();
    assert!(runs(dir.path(), "touch f"), "替身要能執行");
    for command in [
        "$x echo ok", "\"$x\" touch f", "\"$*\" touch f", "$x\"\" touch f", "\"${a[*]}\" touch f", "\"$(true)\" touch f", "$'' touch f", "\"$@\"\"\" touch f",
        "x=env; $x echo ok", "x='env touch'; \"$x\" f", "bash -c 'echo touch f'", "trap - EXIT", "echo <<< 'touch f'",
    ] {
        assert!(!runs(dir.path(), command) && !blocked(command), "{command:?}");
    }
}
