//! D-219（REQ-153 AC-153-14～19、24）：Bash 權限規則逐段比對的端對端測試。
//!
//! 命令只用 `echo`、`touch`、`tee`、`cat` 與不存在的程式；標記檔都在測試的暫存目錄。
//! `PWN` 會換成每個呼叫各自的檔名，檔案存在就代表那一段執行了。
#![cfg(target_os = "linux")]

use crate::d148_support::{Env, Run};
use serde_json::{json, Value};
use crate::d184_support;
use crate::d182_support;
use crate::d148_support;

/// `echo x a` 後面接其他命令的寫法（AC-153-14 未執行）。
const CHAINED: [&str; 22] = [
    "echo x a && touch PWN",
    "false || touch PWN",
    "echo x a; touch PWN",
    "echo x a | tee PWN",
    "echo x a & touch PWN",
    "echo x a\ntouch PWN",
    "echo x a > PWN",
    "echo x a >> PWN",
    "echo x a &> PWN",
    "echo x a 2> PWN",
    "echo x $(touch PWN)",
    "echo x `touch PWN`",
    "echo x \"$(touch PWN)\"",
    "echo x <<E\n$(touch PWN)\nE",
    "(touch PWN)",
    "{ touch PWN; }",
    "if true; then touch PWN; fi",
    "for i in a; do touch PWN; done",
    "case a in a) touch PWN;; esac",
    "f() { touch PWN; }; f",
    DASH_ONLY[0],
    DASH_ONLY[1],
];

/// 只有 dash 會執行 `touch` 的寫法。D-225 起由 bash 執行，`touch PWN` 只是 `echo` 的引數，deny 不必擋；
/// 退回 `sh` 時的判定見 config 的 `operators_follow_the_shell`、`sh_agrees_with_both_readings`。
const DASH_ONLY: [&str; 2] = ["echo x a &>/dev/null touch PWN; wait", "echo x $'\\'; touch PWN #'"];

fn mark(i: usize) -> String {
    format!("pwn{i}")
}

/// 一次執行全部命令。
fn run(env: &Env, permissions: Value, extra: &[&str], commands: &[&str]) -> Run {
    std::fs::create_dir_all(env.path("<P>/sub")).unwrap();
    std::fs::create_dir_all(env.path("<P>/.git/hooks")).unwrap();
    let calls: Vec<(&str, Value)> =
        commands.iter().enumerate().map(|(i, c)| ("bash", json!({"command": c.replace("PWN", &mark(i))}))).collect();
    env.run(permissions, extra, &calls)
}

fn refused(run: &Run, i: usize) -> bool {
    let (text, is_error) = &run.results[i];
    *is_error && ["permission denied", "Permission denied", "needs approval"].iter().any(|m| text.contains(m))
}

fn all_refused(env: &Env, run: &Run, commands: &[&str]) {
    for (i, command) in commands.iter().enumerate() {
        assert!(refused(run, i), "應擋下 {command:?}：{:?}", run.results[i]);
        assert!(!env.path(&format!("<P>/{}", mark(i))).exists(), "不應執行 {command:?}");
    }
}

fn all_ran(run: &Run, commands: &[&str]) {
    for (i, command) in commands.iter().enumerate() {
        assert!(!run.results[i].1, "應執行 {command:?}：{:?}", run.results[i]);
    }
}

#[test]
fn ac14_allow_needs_a_rule_for_every_segment() {
    for rule in ["Bash(echo x *)", "Bash(echo x:*)"] {
        let env = Env::new();
        let done = run(&env, json!({"allow": [rule]}), &[], &CHAINED);
        all_refused(&env, &done, &CHAINED);
    }
    let runs = [
        "echo x a",
        "echo x a && echo x b",
        "echo x \"a && b\"",
        "echo x a # && touch PWN",
        "echo x a 2>&1",
        "echo x a > /dev/null",
        "cd sub && echo x a",
        "if true; then echo x a; fi",
        "echo x 'a\nb'",
        "echo x $HOME $((1+2))",
    ];
    let env = Env::new();
    let done = run(&env, json!({"allow": ["Bash(echo x *)"]}), &[], &runs);
    all_ran(&done, &runs);
    assert!(!env.path("<P>/pwn3").exists());
}

#[test]
fn ac14_other_allow_rules() {
    let env = Env::new();
    let commands = ["git status -s && touch PWN", "git status -s; touch PWN", "git status $(touch PWN)"];
    all_refused(&env, &run(&env, json!({"allow": ["Bash(git status *)"]}), &[], &commands), &commands);
    let env = Env::new();
    let commands = ["echo x && touch PWN"];
    all_refused(&env, &run(&env, json!({"allow": ["Bash(echo x)"]}), &[], &commands), &commands);
    // 兩條規則各涵蓋一段
    let done = run(&env, json!({"allow": ["Bash(echo x)", "Bash(touch *)"]}), &[], &commands);
    assert!(!done.results[0].1 && env.path("<P>/pwn0").exists());
    // 不帶範圍的規則放行全部寫法，受保護路徑除外
    for rule in ["Bash", "Bash(*)"] {
        let env = Env::new();
        let commands = ["echo x a && touch PWN", "(touch PWN)", "echo $(touch PWN)", "echo a > PWN"];
        all_ran(&run(&env, json!({"allow": [rule]}), &[], &commands), &commands);
        assert!((0..4).all(|i| env.path(&format!("<P>/{}", mark(i))).exists()));
        assert!(refused(&run(&env, json!({"allow": [rule]}), &[], &["echo a > .git/hooks/x"]), 0));
    }
}

/// deny、ask 為 `Bash(touch *)` 時應擋下的命令。
fn touching() -> Vec<&'static str> {
    let skip = ["tee PWN", "> PWN"];
    let mut all: Vec<_> = CHAINED.into_iter().filter(|c| !DASH_ONLY.contains(c) && !skip.iter().any(|s| c.ends_with(s))).collect();
    all.extend([
        "FOO=$(touch PWN)",
        "a=($(touch PWN))",
        "[[ -n $(touch PWN) ]]",
        "! touch PWN",
        "while touch PWN; do break; done",
        "set -- 1; for x do touch PWN; done",
        "coproc touch PWN",
        "touch PWN &&",
        "echo 'a; touch PWN",
        "FOO=1 touch PWN",
        "timeout 5 nice touch PWN",
        "env FOO=1 touch PWN",
        "/usr/bin/touch PWN",
        "\\touch PWN",
        "'touch' PWN",
        "echo \"$\\\n(touch PWN)\"",
    ]);
    all
}

/// D-225：照 bash 的解讀放行，而且真的沒有執行 `touch`。
#[test]
fn dash_only_commands_are_harmless_in_bash() {
    let env = Env::new();
    let done = run(&env, json!({"allow": ["Bash"], "deny": ["Bash(touch *)"]}), &[], &DASH_ONLY);
    all_ran(&done, &DASH_ONLY);
    assert!((0..2).all(|i| !env.path(&format!("<P>/{}", mark(i))).exists()));
}

#[test]
fn ac15_deny_and_ask_match_any_segment() {
    let commands = touching();
    for permissions in [
        json!({"allow": ["Bash"], "deny": ["Bash(touch *)"]}),
        json!({"defaultMode": "bypassPermissions", "deny": ["Bash(touch *)"]}),
        json!({"allow": ["Bash"], "ask": ["Bash(touch *)"]}),
        json!({"defaultMode": "bypassPermissions", "ask": ["Bash(touch *)"]}),
    ] {
        let env = Env::new();
        let done = run(&env, permissions, &[], &commands);
        all_refused(&env, &done, &commands);
        for (i, command) in commands.iter().enumerate() {
            assert!(done.results[i].0.contains("Bash(touch *)"), "{command:?} 要附規則：{:?}", done.results[i]);
        }
    }
}

#[test]
fn ac15_text_that_is_not_a_command_still_runs() {
    let env = Env::new();
    let commands = ["echo 'touch pwn'", "echo x # touch pwn", "echo touch pwn", "cat <<'E'\ntouch pwn\n$(touch pwn)\nE"];
    let done = run(&env, json!({"defaultMode": "bypassPermissions", "deny": ["Bash(touch *)"]}), &[], &commands);
    all_ran(&done, &commands);
    assert!(!env.path("<P>/pwn").exists());
}

#[test]
fn ac15_unparsable_commands_are_refused_only_with_scoped_rules() {
    let env = Env::new();
    for list in ["deny", "ask"] {
        let done = run(&env, json!({"defaultMode": "bypassPermissions", list: ["Bash(touch *)"]}), &[], &["echo 'a"]);
        assert!(refused(&done, 0) && done.results[0].0.contains("無法解析"), "{:?}", done.results[0]);
    }
    let done = run(&env, json!({"defaultMode": "bypassPermissions", "deny": ["Edit(x)"]}), &[], &["echo 'a"]);
    assert!(done.results[0].1 && !refused(&done, 0), "交給 shell：{:?}", done.results[0]);
}

#[test]
fn ac15_ask_prompts_once_when_interactive() {
    use crate::d184_support::{tool, tool_result, Sandbox, ASK};
    for command in ["true && touch pwn", "echo $(touch pwn)", "echo 'a"] {
        let sb = Sandbox::new();
        let settings = sb.path("s.json");
        std::fs::write(&settings, json!({"permissions": {"allow": ["Bash"], "ask": ["Bash(touch *)"]}}).to_string()).unwrap();
        let (mut tui, stub) = sb.turn(&["--settings", settings.to_str().unwrap()], vec![tool("bash", json!({"command": command}))]);
        assert!(tui.prompt().unfolded().contains("Bash(touch *)"), "{command}");
        tui.send("\x04"); // 只拒絕這一次
        tool_result(&stub.request(2));
        assert_eq!(tui.raw().matches(ASK).count(), 1, "{command}");
        assert!(!sb.path("proj/pwn").exists(), "{command}");
    }
}

#[test]
fn ac16_prefixes() {
    let env = Env::new();
    let refused_commands = [
        "env FOO=1 echo x a",
        "PATH=/x echo x a",
        "LD_PRELOAD=x echo x a",
        "LANG=$X echo x a",
        "echo a | xargs -n1 echo x a",
        "/bin/echo x a",
        "setsid echo x a",
    ];
    let ran = ["timeout 5 nice echo x a", "timeout -k 1 5 echo x a", "nice -n 5 echo x a", "LANG=C echo x a", "echo a | xargs echo x"];
    let allow = json!({"allow": ["Bash(echo x *)"]});
    all_refused(&env, &run(&env, allow.clone(), &[], &refused_commands), &refused_commands);
    all_ran(&run(&env, allow, &[], &ran), &ran);
}

#[test]
fn ac17_redirections_need_an_edit_rule() {
    let env = Env::new();
    let allow = json!({"allow": ["Bash(echo x *)", "Edit(out.txt)"]});
    let blocked = ["echo x a > other.txt", "echo x a > <O>/new.txt", "F=out.txt; echo x a > $F", "echo x a > $F", "cd sub; echo x a > out.txt"];
    all_refused(&env, &run(&env, allow.clone(), &[], &blocked), &blocked);
    assert!(!run(&env, allow, &[], &["echo x a > out.txt"]).results[0].1);
    assert_eq!(env.get("<P>/out.txt").as_deref(), Some("x a\n"));
    let edits = json!({"defaultMode": "acceptEdits", "allow": ["Bash(echo x *)"]});
    let done = run(&env, edits, &[], &["echo x a > other.txt", "echo x a > <O>/new.txt"]);
    assert!(!done.results[0].1 && env.path("<P>/other.txt").exists(), "{:?}", done.results[0]);
    assert!(refused(&done, 1) && !env.path("<O>/new.txt").exists());
    // deny 的 `Edit` 在 bypassPermissions 也擋重新導向（SA-323）；訊息不附不相干的原因
    let env = Env::new();
    for permissions in [
        json!({"defaultMode": "bypassPermissions", "deny": ["Edit(out.txt)"]}),
        json!({"allow": ["Bash(echo x *)", "Edit(out.txt)"], "deny": ["Edit(out.txt)"]}),
    ] {
        let done = run(&env, permissions, &[], &["echo x a > out.txt"]);
        let text = &done.results[0].0;
        assert!(refused(&done, 0) && text.contains("Edit(out.txt)") && !text.contains("另需核准"), "{text}");
        assert!(!env.path("<P>/out.txt").exists());
    }
}

#[test]
fn ac18_compound_rules() {
    let env = Env::new();
    let rule = "Bash(echo a && touch pwn *)";
    let done = run(&env, json!({"allow": [rule]}), &[], &["echo a && touch pwn b", "echo a && touch pwn c"]);
    assert!(refused(&done, 0) && !env.path("<P>/pwn").exists());
    assert_eq!(done.warnings(rule), 1, "{}", done.stderr);
    assert!(done.stderr.contains("Bash(touch pwn *)"), "建議寫法：{}", done.stderr);
    let done = run(&env, json!({}), &["--allowedTools", rule], &["echo a && touch pwn b"]);
    assert!(refused(&done, 0));
    assert_eq!(done.warnings(rule), 1, "{}", done.stderr);
    let done = run(&env, json!({"defaultMode": "bypassPermissions", "deny": ["Bash(echo a && touch *)"]}), &[], &["echo a && touch pwn"]);
    assert!(refused(&done, 0) && !env.path("<P>/pwn").exists());
    assert_eq!(done.stderr.matches("Bash(echo a").count(), 0, "deny 不警告：{}", done.stderr);
    let done = run(&env, json!({"allow": ["Bash(echo a && touch pwn)"]}), &[], &["echo a && touch pwn"]);
    assert!(!done.results[0].1 && env.path("<P>/pwn").exists());
}

#[test]
fn ac24_long_commands() {
    let line = "0123456789 abcdefgh\n";
    let plain = line.repeat(1000);
    let marked = format!("{}touch pwn\n{}", line.repeat(500), line.repeat(500));
    assert!(plain.len() >= 20_000);
    let doc = |body: &str, end: &str| format!("cat > big.txt <<'E'\n{body}E{end}");
    let deny = json!({"defaultMode": "bypassPermissions", "deny": ["Bash(touch *)"]});
    for body in [&plain, &marked] {
        let env = Env::new();
        let done = run(&env, deny.clone(), &[], &[&doc(body, "")]);
        assert!(!done.results[0].1, "{:?}", done.results[0]);
        assert_eq!(env.get("<P>/big.txt").as_ref(), Some(body));
    }
    let env = Env::new();
    let expanding = format!("cat > big.txt <<E\n{plain}$(touch PWN)\nE");
    let commands = [doc(&plain, "\ntouch PWN"), format!("{} && touch PWN", doc(&plain, "\ntrue")), expanding];
    let commands: Vec<&str> = commands.iter().map(String::as_str).collect();
    all_refused(&env, &run(&env, deny, &[], &commands), &commands);
    let long = doc(&plain, "");
    let allow = json!({"allow": ["Bash(cat *)", "Edit(big.txt)"]});
    let done = run(&env, allow.clone(), &[], &[&long, "cat > big.txt <<'E'\nshort\nE"]);
    assert!(refused(&done, 0), "{:?}", done.results[0]);
    assert!(!done.results[1].1, "{:?}", done.results[1]);
}

/// `--allowedTools`、`--disallowedTools` 與設定檔同一個判定。
#[test]
fn command_line_rules_behave_the_same() {
    let env = Env::new();
    let commands = ["echo x a && touch PWN", "echo x $(touch PWN)", "echo x a > PWN"];
    all_refused(&env, &run(&env, json!({}), &["--allowedTools", "Bash(echo x *)"], &commands), &commands);
    let commands = ["echo x a && touch PWN", "echo x $(touch PWN)", "env A=1 touch PWN"];
    let bypass = json!({"defaultMode": "bypassPermissions"});
    all_refused(&env, &run(&env, bypass, &["--disallowedTools", "Bash(touch *)"], &commands), &commands);
}

#[test]
fn refusals_say_which_segment_and_rule() {
    let env = Env::new();
    let done = run(&env, json!({"allow": ["Bash(echo x *)"]}), &[], &["echo x a && touch pwn", "echo x a > o.txt"]);
    assert!(done.results[0].0.contains("「touch pwn」"), "{:?}", done.results[0]);
    assert!(done.results[1].0.contains("o.txt") && done.results[1].0.contains("Edit"), "{:?}", done.results[1]);
    let deny = json!({"defaultMode": "bypassPermissions", "deny": ["Bash(touch *)"]});
    let done = run(&env, deny, &[], &["echo x a && touch pwn"]);
    assert!(done.results[0].0.contains("「touch pwn」") && done.results[0].0.contains("Bash(touch *)"), "{:?}", done.results[0]);
}

#[test]
fn subagents_use_the_same_rules() {
    use crate::d182_support::{call, Env};
    let env = Env::new();
    let delegate = call("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "general-purpose"}));
    let bash = |c: &str| call("bash", json!({"command": c}));
    let settings = json!({"permissions": {"allow": ["Agent", "Bash(echo x *)", "Bash(a; b *)"], "deny": ["Bash(touch *)"]}});
    let script = vec![vec![delegate], vec![bash("echo x a && touch pwn"), bash("echo x a > pwn"), bash("echo x fine")]];
    let run = env.print(&[], settings, script);
    assert!(env.get("pwn").is_none());
    let sent = json!(run.requests).to_string();
    assert!(sent.contains("Bash(touch *)") && sent.contains("x fine\\\\n"), "{sent}");
    assert_eq!(run.stderr.lines().filter(|l| l.contains("'Bash(a; b *)'")).count(), 1, "{}", run.stderr);
}

/// auto 模式：deny 先判定，不送分類器。
#[test]
fn auto_mode_checks_deny_before_the_classifier() {
    use crate::d182_support::{call, Env};
    let env = Env::new();
    let settings = json!({"permissions": {"deny": ["Bash(touch *)"]}});
    let run = env.print(&["--permission-mode", "auto"], settings, vec![vec![call("bash", json!({"command": "echo x a && touch pwn"}))]]);
    let (text, is_error) = run.result(0);
    assert!(is_error && text.contains("Bash(touch *)"), "{text}");
    assert!(env.get("pwn").is_none());
    assert!(!json!(run.requests).to_string().contains("You are a permission classifier"));
}
