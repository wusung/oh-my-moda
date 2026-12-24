//! D-194：可能清除環境的指令（`sudo`、`env -i`、`env -u`、`exec -c`）之前的變數設定。
//!
//! 只驗證判定結果，不執行任何命令。

use super::inline::{all_critical, fixture, is_critical, none_critical};

/// 直接執行，以及由 `xargs`、`find -exec`、外層的 `sh -c` 執行。
fn everywhere(command: &str) -> [String; 4] {
    // 設定寫在最前面，後面才是執行它的指令
    let (set, rest) = command.split_once(' ').filter(|(set, _)| set.contains('=')).unwrap_or(("", command));
    let quoted = command.replace('\'', "'\\''");
    [command.to_string(), format!("{set} xargs {rest}"), format!("env {set} find . -exec {rest} \\;"), format!("sh -c '{quoted}'")]
}

fn check(commands: &[&str], judge: fn(&[&str])) {
    let all: Vec<String> = commands.iter().flat_map(|c| everywhere(c)).collect();
    judge(&all.iter().map(String::as_str).collect::<Vec<_>>());
}

const CLEARS: [&str; 16] = [
    "sudo", "sudo -E", "sudo -u root", "env -i", "env -", "env -u D", "env -uD", "env --unset=D", "env --ignore-environment", "env -i A=1", "sudo env", "nohup sudo",
    "env -i nice", "env sudo A=1", "timeout 5 env -i", "setsid env -i",
];

#[test]
fn values_set_before_the_environment_is_cleared_are_not_certain() {
    let commands: Vec<String> = CLEARS.iter().map(|clear| format!("D=sub {clear} sh -c 'rm -rf \"$D\"/*'")).collect();
    check(&commands.iter().map(String::as_str).collect::<Vec<_>>(), all_critical);
    // `exec` 是 shell 內建指令，`xargs`、`find` 不能執行；仍在各層的腳本中檢查
    let execs = ["exec -c", "exec -cl", "exec -lc", "exec -c -a x", "exec -ca x", "command exec -c", "builtin exec -c", "exec -c nohup"];
    let commands: Vec<String> = execs.iter().map(|exec| format!("D=sub {exec} sh -c 'rm -rf \"$D\"/*'")).collect();
    check(&commands.iter().map(String::as_str).collect::<Vec<_>>(), all_critical);
    all_critical(&[
        "export D=sub; exec -c sh -c 'rm -rf \"$D\"/*'", "D=sub xargs sudo sh -c 'rm -rf \"$D\"/*'", "env D=sub find . -exec sudo sh -c 'rm -rf \"$D\"/*' \\;",
        "D=sub xargs --process-slot-var=D sh -c 'rm -rf \"$D\"/*'", "D=sub env -i sh -c 'sh -c \"rm -rf \\\"\\$D\\\"/*\"'", "sudo D=sub env -i sh -c 'rm -rf \"$D\"/*'",
        "D=sub sh -c 'xargs sudo sh -c \"rm -rf \\\"\\$D\\\"/*\"'", "D=sub sudo sh -c \"rm -rf \\\"\\$D\\\"/*\"",
    ]);
}

/// 設定可能還在（`sudo -E`、`env -u` 其他變數），其內容仍要判定。
#[test]
fn values_that_may_survive_are_still_judged() {
    let commands: Vec<String> =
        CLEARS.iter().flat_map(|clear| ["D=/", "D=$PWD", "D=."].map(|set| format!("{set} {clear} sh -c 'rm -rf \"$D\"'"))).collect();
    check(&commands.iter().map(String::as_str).collect::<Vec<_>>(), all_critical);
    all_critical(&[
        "export D=/; sudo -E sh -c 'rm -rf \"$D\"'", "D=/ exec -c sh -c 'rm -rf \"$D\"'", "D=/ sudo -E sh -c 'sh -c \"rm -rf \\\"\\$D\\\"\"'",
        "D=/ sudo -E sh -c 'a && D=x; rm -rf \"$D\"'", "D=/ sudo -E sh -c 'read x; rm -rf \"$D\"'",
    ]);
    let fx = fixture();
    fx.protected(&["D=.git/config sudo -E sh -c 'rm \"$D\"'"]);
}

#[test]
fn home_may_be_cleared() {
    let clears = ["sudo", "env -i", "env -u HOME", "env -", "exec -c"];
    let commands: Vec<String> =
        clears.iter().flat_map(|clear| ["/usr", ""].map(|below| format!("HOME=/x {clear} sh -c 'rm -rf \"$HOME{below}\"'"))).collect();
    check(&commands.iter().map(String::as_str).collect::<Vec<_>>(), all_critical);
}

/// 清除之後的設定，以及不清除環境的包裝，內容是確定的。
#[test]
fn values_set_after_clearing_are_certain() {
    check(
        &[
            "sudo D=sub sh -c 'rm -rf \"$D\"/*'", "env -i D=sub sh -c 'rm -rf \"$D\"/*'", "env -u D D=sub sh -c 'rm -rf \"$D\"/*'", "env - D=sub sh -c 'rm -rf \"$D\"/*'",
            "D=sub nohup sh -c 'rm -rf \"$D\"/*'", "D=sub nice -n 5 timeout 5 sh -c 'rm -rf \"$D\"/*'", "D=/ env -i D=sub sh -c 'rm -rf \"$D\"/*'",
            "D=sub setsid stdbuf -oL sh -c 'rm -rf \"$D\"/*'", "sudo D=sub nohup sh -c 'rm -rf \"$D\"/*'",
        ],
        none_critical,
    );
    none_critical(&[
        "D=sub exec sh -c 'rm -rf \"$D\"/*'", "D=sub exec -a c sh -c 'rm -rf \"$D\"/*'", "D=sub command sh -c 'rm -rf \"$D\"/*'", "exec -c env D=sub sh -c 'rm -rf \"$D\"/*'",
        "D=/ sudo sh -c 'D=sub; rm -rf \"$D\"/*'", "D=/ sudo env D=sub sh -c 'rm -rf \"$D\"/*'", "time D=sub sh -c 'rm -rf \"$D\"/*'",
    ]);
}

/// `time` 是 bash 的關鍵字，後面還可以設定變數。
#[test]
fn assignments_after_time() {
    let fx = fixture();
    for command in ["time D=1 sh -c 'rm -rf ~'", "time -p D=/ sh -c 'rm -rf \"$D\"'", "D=sub; time D= sh -c 'rm -rf \"$D\"/*'", "time D=1 rm -rf ~"] {
        assert!(is_critical(&fx, command), "{command} → {:?}", fx.bash(command));
    }
}

/// 雙引號中的 `$PWD` 由外層展開，不受 `env -C` 影響；連續的 `env -C` 從前一個目錄開始。
#[test]
fn directories_set_by_wrappers() {
    all_critical(&[
        "env -C sub sh -c \"rm -rf $PWD\"", "sudo -D sub sh -c \"rm -rf $PWD\"", "find sub -execdir sh -c \"rm -rf $PWD\" \\;", "xargs env -C sub sh -c 'rm -rf \"$1\"' _ \"$PWD\"",
        "env -C sub env -C .. sh -c 'rm -rf .'", "env -C sub env -C .. rm -rf .", "env -C sub env -C ~ sh -c 'rm -rf proj'", "env -C sub sudo -D / sh -c 'rm -rf etc'",
    ]);
    fixture().ordinary(&["env -C sub env -C deep sh -c 'rm -rf .'", "env -C sub sh -c 'rm -rf \"$PWD\"'", "env -C .. env -C other sh -c 'rm -rf x'"]);
}
