//! D-194：`sh -c` 等內嵌腳本中的刪除與寫入（REQ-289 f-3、AC-289-09、G 段 `-c` 列）。
//!
//! 只驗證判定結果，不執行任何命令。

use std::time::{Duration, Instant};

use super::Fx;
use crate::permission::protected::Hit;

pub(super) const SHELLS: [&str; 6] = ["sh", "bash", "zsh", "dash", "ksh", "/bin/sh"];

pub(super) fn fixture() -> Fx {
    let fx = Fx::new();
    std::fs::create_dir_all(fx.at("home/proj/logs/a/b")).unwrap();
    fx
}

pub(super) fn is_critical(fx: &Fx, command: &str) -> bool {
    matches!(fx.bash(command), Some(Hit::CriticalRemoval(_)))
}

/// 一次列出全部不符的例子。
pub(super) fn all_critical(commands: &[&str]) {
    let fx = fixture();
    let missed: Vec<_> = commands.iter().filter(|c| !is_critical(&fx, c)).collect();
    assert!(missed.is_empty(), "應為關鍵路徑：{missed:#?}");
}

pub(super) fn none_critical(commands: &[&str]) {
    let fx = fixture();
    let wrong: Vec<_> = commands.iter().map(|c| (c, fx.bash(c))).filter(|(_, hit)| !matches!(hit, None | Some(Hit::UnknownRemoval(_)))).collect();
    assert!(wrong.is_empty(), "不應命中：{wrong:#?}");
}

/// 外面再包一層 `sh -c "…"`。
pub(super) fn wrapped(command: &str) -> String {
    let escaped: String = command.chars().flat_map(|c| if "\\\"$`".contains(c) { vec!['\\', c] } else { vec![c] }).collect();
    format!("sh -c \"{escaped}\"")
}

/// G 段左欄：每種 shell × 每種內容。
#[test]
fn critical_removals_in_every_shell() {
    let fx = fixture();
    let scripts = [
        "'rm -rf ~'", "'rm -rf .'", "'rm -rf /etc'", "'rm -rf logs/*/*'", "'rm -rf \"$D\"/*'", "'rm -rf \"$(pwd)\"'", "'rm -rf \"$1\"/*'",
        "\"rm -rf \\\"$1\\\"/*\" _ x", "\"rm -rf ~\"", "rm\\ -rf\\ ~",
    ];
    for shell in SHELLS {
        for script in scripts {
            for command in [format!("{shell} -c {script}"), format!("find . -exec {shell} -c {script} \\;")] {
                assert!(is_critical(&fx, &command), "{command} → {:?}", fx.bash(&command));
            }
        }
    }
}

#[test]
fn options_and_wrappers_before_the_script() {
    all_critical(&[
        "bash -lc 'rm -rf ~'", "bash -ec 'rm -rf ~'", "bash -xec 'rm -rf .'", "bash -lc 'rm -rf .'", "sh -e -c 'rm -rf ~'", "sh -c -e 'rm -rf ~'",
        "sh -c -- 'rm -rf ~'", "bash -o pipefail -c 'rm -rf ~'", "bash -eo pipefail -c 'rm -rf ~'", "bash -co pipefail 'rm -rf ~'",
        "bash +x -c 'rm -rf ~'", "bash --norc --rcfile f -c 'rm -rf ~'", "bash -O extglob -c 'rm -rf ~'", "bash -s -c 'rm -rf ~'",
        "zsh -oerrexit -c 'rm -rf ~'", "zsh --emulate sh -c 'rm -rf ~'", "bash --posix -c 'rm -rf ~'",
        "env sh -c 'rm -rf ~'", "env - sh -c 'rm -rf ~'", "env -i A=1 bash -c 'rm -rf ~'", "sudo sh -c 'rm -rf ~'", "sudo -u root sh -c 'rm -rf ~'",
        "timeout 5 sh -c 'rm -rf ~'", "nohup nice -n 5 sh -c 'rm -rf ~'", "A=1 sh -c 'rm -rf ~'", "exec sh -c 'rm -rf ~'", "command sh -c 'rm -rf ~'",
        "setsid sh -c 'rm -rf ~'", "setsid bash -c 'rm -rf ~'", "stdbuf -oL bash -c 'rm -rf ~'",
        "xargs sh -c 'rm -rf ~'", "ls | xargs -n 1 sh -c 'rm -rf \"$1\"/*' _", "ls | xargs -I{} env bash -c 'rm -rf ~'",
        "find . -name x -exec sudo sh -c 'rm -rf ~' _ {} +", "find . -exec true \\; -exec sh -c 'rm -rf ~' \\;", "find . -ok sh -c 'rm -rf ~' \\;",
        "find / -execdir sh -c 'rm -rf usr' \\;", "find . -exec timeout 5 xargs sh -c 'rm -rf ~' \\;",
        "a && (b; sh -c 'rm -rf ~')", "echo \"$(sh -c 'rm -rf ~')\"", "sh -c 'a' && sh -c 'rm -rf ~'",
    ]);
}

/// G 段右欄與 AC-289-09 的反例。
#[test]
fn ordinary_scripts_are_not_critical() {
    // `bash` 另見 `inline_shells`：D-225 會把它的腳本當成不知何時執行的文字
    for shell in SHELLS.iter().filter(|s| **s != "bash") {
        let commands = [
            "'rm -rf sub'", "'rm -rf \"$1\"/*' _ {}", "'rm -rf \"$1\"/*' _ sub", "'rm -rf \"$D\"'", "\"$CMD\"", "'cd logs && rm -rf a'",
            "'cargo test'", "'rm -rf \"${1:?}\"/*'", "'rm -rf \"$0\"/*' sub", "'echo \"rm -rf ~\"'",
        ];
        let commands: Vec<_> = commands.iter().map(|script| format!("{shell} -c {script}")).collect();
        none_critical(&commands.iter().map(String::as_str).collect::<Vec<_>>());
    }
    none_critical(&[
        "find . -execdir sh -c 'rm -rf \"$1\"' _ {} \\;",
        "python3 -c 'rm -rf ~'", "fish -c 'rm -rf ~'",
        "bash script.sh", "bash script.sh -c 'rm -rf ~'", "sh -e x.sh 'rm -rf ~'", "bash --version -c 'rm -rf ~'", "command -v sh -c 'rm -rf ~'",
        "find . -exec rm -rf {} +", "xargs rm -rf", "echo sh -c 'rm -rf ~'", "sh -c", "sh", "sh -c ''", "find", "find . -exec", "xargs",
        "sh -c \"rm -rf \\\"${1:?}\\\"/*\"",
    ]);
}

/// 交給 shell 標準輸入的文字也會執行（D-225）。
#[test]
fn scripts_given_as_input() {
    for shell in SHELLS {
        all_critical(&[&format!("{shell} <<E\nrm -rf ~\nE"), &format!("echo 'rm -rf ~' | {shell}"), &format!("{shell} <<< 'rm -rf ~'")]);
    }
}

/// 後面的引數依序是 `$0`、`$1`…，以實際內容判定。
#[test]
fn arguments_become_positional_parameters() {
    all_critical(&[
        "sh -c 'rm -rf \"$1\"' _ /", "sh -c 'rm -rf \"$1\"' _ ~", "sh -c 'rm -rf $1' _ '/*'", "sh -c 'rm -rf $1' _ 'a /'", "sh -c 'rm -rf \"$1\"' _ \"$PWD\"",
        "sh -c 'rm -rf \"$1\"' _ \"$(pwd)\"", "sh -c 'rm -rf \"$1\"/*' _ ''", "sh -c 'rm -rf \"$1\"/*' _ \"$X\"", "sh -c 'rm -rf \"$1\"/*' _ $X",
        "sh -c 'rm -rf \"$2\"/*' _ x", "sh -c 'rm -rf \"$0\"' /", "sh -c 'rm -rf \"$2\"' _ $X /", "sh -c 'rm -rf \"$1\"/*' x", "D=/; sh -c 'rm -rf \"$1\"' _ $D",
        "sh -c 'shift; rm -rf \"$1\"/*' _ a", "sh -c 'f() { rm -rf \"$1\"/*; }; f' _ a", "sh -c 'read x; rm -rf \"$1\"' _ /",
    ]);
    // `Fx::bash` 會把 `@` 換成暫存目錄，這裡直接判定
    let fx = fixture();
    let hit = |c: &str| fx.check("bash", serde_json::json!({ "command": c }));
    for c in ["sh -c 'rm -rf \"$@\"' _ a /", "sh -c 'rm -rf \"$@\"/*'", "sh -c 'shift; rm -rf \"$@\"' _ a /", "sh -c 'shift; rm -rf $@/' _ a"] {
        assert!(matches!(hit(c), Some(Hit::CriticalRemoval(_))), "{c} → {:?}", hit(c));
    }
    assert!(!matches!(hit("sh -c 'rm -rf \"$@\"' _ a b"), Some(Hit::CriticalRemoval(_))));
    none_critical(&["sh -c 'rm -rf \"$1\"/*' _ \"${X:?}\"", "sh -c 'rm -rf \"$1/$2\"' _ a b", "sh -c 'shift; rm -rf \"$1\"' _ a b"]);
}

/// 內層只看得到 `export` 或寫在命令前面的變數。
#[test]
fn only_exported_variables_reach_the_script() {
    all_critical(&[
        "D=sub; sh -c 'rm -rf \"$D\"/*'", "a && export D=sub; sh -c 'rm -rf \"$D\"/*'", "export D=/; sh -c 'rm -rf \"$D\"'", "D=/; export D; sh -c 'rm -rf $D'",
        "D=/ sh -c 'rm -rf \"$D\"'", "env D=/ sh -c 'rm -rf \"$D\"'", "export D=$(pwd); sh -c 'rm -rf \"$D\"'", "export D=sub; env -i sh -c 'rm -rf \"$D\"/*'",
        "export D=sub; env -u D sh -c 'rm -rf \"$D\"/*'", "export D=sub; sudo sh -c 'rm -rf \"$D\"/*'", "export D=sub; export -n D; sh -c 'rm -rf \"$D\"/*'",
        "export D=sub; unset D; sh -c 'rm -rf \"$D\"/*'", "export D=sub; D= sh -c 'rm -rf \"$D\"/*'", "export D=sub; env 'D=' sh -c 'rm -rf \"$D\"/*'",
        "find . -name D=sub -exec sh -c 'rm -rf \"$D\"/*' \\;", "env -i sh -c 'rm -rf \"$HOME/usr\"'", "HOME=/ sh -c 'rm -rf \"$HOME/usr\"'",
        "HOME=/; sh -c 'rm -rf \"$HOME/usr\"'", "sh -c 'rm -rf \"$HOME\"'", "sh -c 'rm -rf \"$PWD\"'", "PWD=/x; sh -c 'rm -rf \"$PWD\"'",
        "sh -c 'export D=sub; D=; rm -rf \"$D\"/*'",
    ]);
    none_critical(&[
        "export D=sub; sh -c 'rm -rf \"$D\"/*'", "D=sub; export D; sh -c 'rm -rf \"$D\"/*'", "D=sub sh -c 'rm -rf \"$D\"/*'", "env D=sub sh -c 'rm -rf \"$D\"/*'",
        "env -i D=sub sh -c 'rm -rf \"$D\"/*'", "sh -c 'D=sub; rm -rf \"$D\"/*'", "if a; then sh -c 'D=sub; rm -rf \"$D\"/*'; fi", "sh -c 'rm -rf \"$HOME/other/x\"'",
    ]);
}

/// 雙引號內的變數由外層先展開，內層的同名變數與引數不影響。
#[test]
fn the_outer_shell_expands_double_quotes() {
    all_critical(&[
        "find . -exec sh -c \"rm -rf \\\"$1\\\"/*\" _ {} \\;", "sh -c \"rm -rf '$D'/*\"", "sh -c \"D=sub; rm -rf $D/*\"", "D=/; sh -c \"rm -rf $D\"",
        "D=.; sh -c \"rm -rf '$D'\"", "sh -c \"rm -rf $PWD\"", "sh -c \"rm -rf '$(pwd)'\"", "D=$(pwd); sh -c \"rm -rf $D\"", "sh -c \"rm -rf $HOME\"",
        "set -- /; sh -c \"rm -rf $1\"", "sh -c \"sh -c 'rm -rf $D/*'\"",
    ]);
    none_critical(&["D=sub; sh -c \"rm -rf $D/*\"", "sh -c \"rm -rf \\\"$D\\\"\"", "sh -c \"rm -rf sub/$D\"", "sh -c \"echo $D; rm -rf sub\""]);
}

#[test]
fn directories_inside_and_outside_the_script() {
    let fx = fixture();
    all_critical(&[
        "cd sub && sh -c 'rm -rf ..'", "sh -c 'cd sub'; rm -rf .", "bash -c 'cd sub'; rm -rf .", "cd sub; sh -c 'cd ..; rm -rf .'", "env -C .. sh -c 'rm -rf proj'",
        "sh -c 'cd logs && rm -rf a/*'", "cd logs && sh -c 'rm -rf *'", "cd $X && sh -c 'rm -rf a'", "sh -c 'D=sub'; rm -rf \"$D\"/*",
        "D=sub; sh -c 'D='; sh -c 'rm -rf .'",
    ]);
    fx.ordinary(&["cd sub && sh -c 'rm -rf .'", "sh -c 'cd sub && rm -rf .'", "env -C sub sh -c 'rm -rf .'", "D=x; sh -c 'cd sub'; rm -rf x"]);
}

/// 寫入受保護路徑與直接執行的結果相同。
#[test]
fn protected_writes_inside_scripts() {
    let fx = fixture();
    let commands = ["echo x > .git/config", "touch .git/x", "cd .git && touch x", "cp a.txt .git/hooks/p", "sed -i p .bashrc"];
    for command in commands {
        let quoted = command.replace('\'', "'\\''");
        for shell in SHELLS {
            for outer in ["", "find . -exec ", "xargs "] {
                fx.protected(&[&format!("{outer}{shell} -c '{quoted}'")]);
            }
        }
        fx.protected(&[&wrapped(command), &wrapped(&wrapped(command))]);
    }
    fx.protected(&["cd .git; sh -c 'touch x'", "sh -c 'rm -rf .git'"]);
    fx.ordinary(&["sh -c 'cat .git/config'", "sh -c 'echo x > out'", "sh -c 'cargo test > log 2>&1'", "cd sub && bash -c 'touch x'"]);
}

#[test]
fn nested_scripts() {
    all_critical(&["sh -c \"sh -c 'rm -rf ~'\"", "bash -c 'sh -c \"rm -rf .\"'", "sh -c 'sudo env bash -c \"rm -rf ~\"'", "sh -c '(a; sh -c \"rm -rf ~\")'"]);
    none_critical(&["sh -c \"sh -c 'rm -rf sub'\"", "sh -c 'sh -c \"rm -rf \\\"\\$1\\\"/*\" _ x'"]);
    let fx = fixture();
    for (inner, critical) in [("rm -rf ~", true), ("rm -rf sub", false)] {
        let command = (0..10).fold(inner.to_string(), |c, _| wrapped(&c));
        within_a_second(&fx, &command, critical);
    }
}

/// 機器忙碌時單次耗時不準，取最多 5 次中最快的一次。
fn within_a_second(fx: &Fx, command: &str, critical: bool) {
    let fast = (0..5).any(|_| {
        let start = Instant::now();
        assert_eq!(is_critical(fx, command), critical, "{command:.200}");
        start.elapsed() < Duration::from_secs(1)
    });
    assert!(fast, "5 次都超過 1 秒：{command:.200}");
}

#[test]
fn many_scripts_are_judged_quickly() {
    let fx = fixture();
    for (segment, critical) in [("sh -c 'rm -rf sub'", false), ("bash -c 'cd sub; rm -rf \"$1\"/*' _ x", true), ("cd m; sh -c 'rm -rf \"$PWD\"/x'", true), ("export A=x; bash -c '[[ a ]] && rm -rf sub'", false)] {
        within_a_second(&fx, &vec![segment; 200].join("; "), critical);
    }
}

/// 刪除命令只在引數裡時，內容過長仍要看得出來；訊息只顯示命令中的寫法。
#[test]
fn overlong_scripts_are_judged_with_their_arguments() {
    let fx = fixture();
    let many = "$2".repeat(300);
    let command = |removal: &str| format!("sh -c 'sh -c \"$1\" _ \"$1\" \"{many}\"' _ '{removal}' {}", "x".repeat(200));
    let Some(Hit::CriticalRemoval(shown)) = fx.bash(&command("rm -rf ~")) else { panic!("應為關鍵路徑") };
    let shown = shown.display().to_string();
    assert!(shown.chars().count() <= 220 && !shown.contains("xxxx"), "{shown}");
    assert!(!is_critical(&fx, &command("cat a")));
}

/// `bypassPermissions` 寫入受保護路徑照常執行，但刪除關鍵路徑須詢問（見 `decision`，AC-153-13）。
#[test]
fn bypass_mode_still_runs_removals_in_scripts() {
    use crate::permission::{classify_tool, decide, Decision, ToolClass};
    use crate::permission_rules::RuleDecision;
    use crate::settings::{PermissionMode, PermissionPrompts};
    let fx = fixture();
    let decision = |mode, command: &str| {
        let class = classify_tool("bash", &serde_json::json!({ "command": command }), &fx.at("home/proj"), Some(&fx.at("home")), true);
        assert!(matches!(class, ToolClass::Guarded { hit: Hit::CriticalRemoval(_), .. }), "{command}");
        decide(mode, PermissionPrompts::User, true, class, &RuleDecision::Unmatched, false, None, "bash")
    };
    for command in ["sh -c 'rm -rf ~'", "bash -c 'rm -rf /'", "sh -c 'rm -rf .'"] {
        // bypassPermissions：刪除關鍵路徑須詢問（AC-153-13）
        assert!(matches!(decision(PermissionMode::BypassPermissions, command), Decision::Prompt { .. }), "{command}");
        assert!(matches!(decision(PermissionMode::Manual, command), Decision::Prompt { .. }), "{command}");
        // 不分模式的系統破壞指令檢查只看最外層
        assert_eq!(crate::safety_refusal::safety_refusal_reason(command), None, "{command}");
    }
    assert!(crate::safety_refusal::safety_refusal_reason("rm -rf ~").is_some());
}
