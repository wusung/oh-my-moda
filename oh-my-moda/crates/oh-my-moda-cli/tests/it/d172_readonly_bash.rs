//! D-172（REQ-304 A 階段）：唯讀的 Bash 命令在 `-p` 免詢問；其餘照舊不執行。
//!
//! 一律使用 127.0.0.1 stub、假 token 與暫存目錄。每個命令的判定由 `oh-my-moda-config` 的單元測試檢查，
//! 這裡確認接線：命令真的執行了，不該執行的沒有留下檔案。
#![cfg(unix)]

use crate::d148_support::*;
use serde_json::{json, Value};
use crate::d148_support;

fn bash(command: &str) -> (&'static str, Value) {
    ("bash", json!({ "command": command }))
}

fn run(env: &Env, permissions: Value, extra: &[&str], commands: &[&str]) -> Run {
    let calls: Vec<_> = commands.iter().map(|c| bash(c)).collect();
    env.run(permissions, extra, &calls)
}

#[track_caller]
fn executed(run: &Run, commands: &[&str]) {
    for (i, command) in commands.iter().enumerate() {
        assert!(!run.denied(i) && run.results[i].0.contains("\"status\""), "應執行 {command}：{:?}", run.results[i]);
    }
}

#[track_caller]
fn refused(run: &Run, commands: &[&str]) {
    for (i, command) in commands.iter().enumerate() {
        let (text, is_error) = &run.results[i];
        // 執行失敗的命令也是 is_error，但結果帶有 `status`
        let stopped = run.denied(i) || text.contains("NOT performed");
        assert!(*is_error && stopped && !text.contains("\"status\"") && !text.contains("TOP"), "不應執行 {command}：{text}");
    }
}

/// 工作目錄：`a.txt`、`b.txt`、`x.rs`，子目錄 `sub`。
fn project() -> Env {
    let env = Env::new();
    for (name, text) in [("a.txt", "L1\nL2\n"), ("b.txt", "x\n"), ("x.rs", "x\n")] {
        env.put(&format!("<P>/{name}"), text);
    }
    env
}

/// L4：修正前這些命令全部被拒。
#[test]
fn l4_everyday_commands_run_without_asking() {
    let commands = [
        "ls", "cat a.txt", "ls | wc -l", "grep -rn x .", "find . -name '*.rs'", "head -20 a.txt", "wc -l *.txt", "pwd", "LANG=C ls # c",
        "cat < a.txt 2>/dev/null", "cat <<'E'\n$(touch z)\nE", "cd sub && ls", "timeout 5 ls && command pwd", "echo \"$HOME\" ~", "sort a.txt | uniq -c",
    ];
    let env = project();
    let result = run(&env, json!({}), &[], &commands);
    executed(&result, &commands);
    assert!(result.results[1].0.contains("L1") && result.results[4].0.contains("x.rs"), "{:?}", result.results);
    assert!(result.results[10].0.contains("$(touch z)") && env.get("<P>/z").is_none());
}

/// AC-304-22：`ps -auxe` 會列出其他行程的環境變數。失敗時不印出 `ps` 的輸出。
#[test]
fn ac_304_22_ps() {
    let result = run(&project(), json!({}), &[], &["ps -auxe", "ps -ef"]);
    let ran = |i: usize| result.results[i].0.contains("\"status\"");
    assert!(!ran(0), "ps -auxe 執行了");
    assert!(result.results[0].1 && result.results[0].0.contains("NOT performed"), "{}", result.results[0].0);
    assert!(ran(1), "ps -ef 沒有執行");
}

/// D-270：`-I` 是 `--time-style` 的值，後面的目錄在工作目錄外。
#[test]
fn d270_a_directory_after_a_long_option_with_a_value() {
    let commands = ["ls -R --time-style -I <O>"];
    let result = run(&project(), json!({}), &[], &commands);
    refused(&result, &commands);
    assert!(!result.results[0].0.contains("secret.txt"), "{}", result.results[0].0);
}

/// D-271：未加引號的 `--include=*.rs`；`--include=*` 展開成兩個引數時，兩個都是選項。
#[test]
fn d271_grep_filters_with_an_unquoted_wildcard() {
    let env = project();
    let commands = ["grep -rl x --include=*.rs .", "grep -rl x --exclude=*.rs --exclude-dir=s* ."];
    let result = run(&env, json!({}), &[], &commands);
    executed(&result, &commands);
    let found = |result: &Run, i: usize| ["./x.rs", "./b.txt"].map(|name| result.results[i].0.contains(name));
    assert_eq!((found(&result, 0), found(&result, 1)), ([true, false], [false, true]), "{:?}", result.results);

    env.put("<P>/--include=a.txt", "");
    env.put("<P>/--include=b.txt", "");
    let result = run(&env, json!({}), &[], &["grep -rl x --include=* ."]);
    executed(&result, &["grep -rl x --include=* ."]);
    assert_eq!(found(&result, 0), [false, true], "{:?}", result.results);

    let commands = ["grep -r x --include=*.txt ..", "grep -r x *"];
    refused(&run(&env, json!({}), &[], &commands), &commands);
}

/// AC-304-04、05、06、07、17、19。
#[test]
fn commands_that_write_or_leave_the_directory_are_refused() {
    let env = project();
    env.put("<P>/opts", "../../o/secret.txt");
    env.link("<O>/secret.txt", "<P>/link");
    let commands = [
        "ls && touch z", "ls; rm a.txt", "ls | tee z", "ls $(touch z)", "ls `touch z`", "ls \"$(touch z)\"", "ls &touch z", "ls\ntouch z",
        "find . -name a.txt -delete", "sort a.txt -oz", "sort --outp=z a.txt", "sed -n 's/L/x/w z' a.txt", "ls | sed 's/a/touch z/e'", "date --s=1",
        "ls > z", "echo x >> a.txt", "cat ../secret.txt", "cat ~/secret.txt", "cat link", "cat *", "cat < ../secret.txt", "grep --file=../secret.txt a.txt",
        "cd sub && cat ../../secret.txt", "strings @opts", "git commit -m x", "echo $'a'", "ls \\\n-l", "[[ -f a.txt && 1 -lt 2 ]] && ls",
        "[[ -n $(touch pwn) ]]", "[[ 'a[$(touch pwn)]' -eq 0 ]]", "[[ a == a ]] > f", "[ -v 'a[$(touch pwn)]' ]", "PATH=. ls",
    ];
    refused(&run(&env, json!({}), &[], &commands), &commands);
    assert_eq!(env.get("<P>/a.txt").as_deref(), Some("L1\nL2\n"));
    for name in ["z", "pwn", "f"] {
        assert!(env.get(&format!("<P>/{name}")).is_none(), "{name}");
    }
}

/// AC-304-07：`--add-dir` 的目錄視為工作目錄。
#[test]
fn ac_304_07_additional_directories() {
    let env = project();
    let commands = ["cat ../../o/secret.txt"];
    refused(&run(&env, json!({}), &[], &commands), &commands);
    let result = run(&env, json!({}), &["--add-dir", "<O>"], &commands);
    executed(&result, &commands);
}

/// AC-304-08：規則與模式。
#[test]
fn ac_304_08_rules_and_modes() {
    let env = project();
    let ls = ["ls", "ls -la", "ls && pwd"];
    refused(&run(&env, json!({"ask": ["Bash(ls *)"]}), &[], &ls), &ls);
    executed(&run(&env, json!({"ask": ["Bash(ls *)"]}), &[], &["cat a.txt"]), &["cat a.txt"]);
    refused(&run(&env, json!({"ask": ["Bash"]}), &[], &["ls", "pwd"]), &["ls", "pwd"]);
    refused(&run(&env, json!({"deny": ["Bash(ls *)"]}), &[], &["ls", "ls && pwd"]), &["ls", "ls && pwd"]);
    let reads = ["cat a.txt", "grep L1 a.txt"];
    refused(&run(&env, json!({"deny": ["Read(./a.txt)"]}), &[], &reads), &reads);
    executed(&run(&env, json!({"deny": ["Read(./a.txt)"]}), &[], &["ls", "cat b.txt"]), &["ls", "cat b.txt"]);
    let mixed = ["ls && touch z", "touch y && ls | wc -l"];
    executed(&run(&env, json!({"allow": ["Bash(touch *)"]}), &[], &mixed), &mixed);
    assert!(env.get("<P>/z").is_some() && env.get("<P>/y").is_some());
    let unsafe_after = ["touch w && cat a.txt", "touch w; ls *", "touch w && grep -r L1", "ls & touch w"];
    refused(&run(&env, json!({"allow": ["Bash(touch *)"]}), &[], &unsafe_after), &unsafe_after);
    let state = ["export PATH=. && ls", "alias pwd=x; id"];
    refused(&run(&env, json!({"allow": ["Bash(export *)", "Bash(alias *)"]}), &[], &state), &state);
    assert!(env.get("<P>/w").is_none());
    for mode in ["default", "acceptEdits", "plan", "dontAsk"] {
        executed(&run(&env, json!({"defaultMode": mode}), &[], &["ls", "cat a.txt | wc -l"]), &["ls", "cat a.txt | wc -l"]);
    }
    for mode in ["plan", "dontAsk"] {
        run(&env, json!({"defaultMode": mode}), &[], &["touch t"]);
        assert!(env.get("<P>/t").is_none(), "{mode}");
    }
    let outside = ["du -sh ..", "realpath ../../o/secret.txt"];
    refused(&run(&env, json!({"blockReadsOutsideWorkingDirectories": true}), &[], &outside), &outside);
}

const SWEEPING: [&str; 11] = [
    "grep -r L1 .", "grep -rn L1", "rg L1 .", "cat s*.txt", "cat *.txt", "head -5 *", "wc -l *.txt", "diff -r . sub", "diff . sub",
    "cd sub && grep -r L1 ..", "ls && cat *.txt",
];

/// AC-304-20 的目錄：`a.txt`、`secret.txt`、`sub/b.txt`。
fn secret_project() -> Env {
    let env = Env::new();
    for name in ["ok.txt", "sub/a.txt", "sub/deep/secret.txt", "secrets/k.txt"] {
        std::fs::remove_file(env.path(&format!("<P>/{name}"))).unwrap();
    }
    for dir in ["sub/deep", "secrets"] {
        std::fs::remove_dir(env.path(&format!("<P>/{dir}"))).unwrap();
    }
    env.put("<P>/a.txt", "L1\n");
    env.put("<P>/secret.txt", "L1 TOPSECRET\n");
    env.put("<P>/sub/b.txt", "L1\n");
    env
}

/// `rg` 不一定安裝；沒有時不算唯讀，只略過「應執行」的檢查。
fn available(commands: &[&'static str]) -> Vec<&'static str> {
    let installed = |name: &str| std::env::split_paths(&std::env::var_os("PATH").unwrap()).any(|d| d.join(name).is_file());
    commands.iter().filter(|c| !c.starts_with("rg") || installed("rg")).copied().collect()
}

#[test]
fn ac_304_20_sweeping_reads_ask_when_a_read_rule_may_apply() {
    let env = secret_project();
    let plain = available(&SWEEPING);
    executed(&run(&env, json!({}), &[], &plain), &plain);
    let free = ["ls", "ls *", "find . -name '*.txt'", "cat a.txt", "grep L1 a.txt", "ls | head -3"];
    let mut commands = SWEEPING.to_vec();
    commands.push("grep -r L1 sub");
    let flag: [&str; 2] = ["--disallowedTools", "Read(./secret.txt)"];
    let sources: [(Value, &[&str]); 3] =
        [(json!({"deny": ["Read(./secret.txt)"]}), &[]), (json!({"ask": ["Read(./secret.txt)"]}), &[]), (json!({}), &flag)];
    for (permissions, extra) in sources {
        refused(&run(&env, permissions.clone(), extra, &commands), &commands);
        executed(&run(&env, permissions, extra, &free), &free);
    }
}

#[test]
fn ac_304_20_rules_that_cannot_reach_do_not_matter() {
    let env = secret_project();
    let deny = |rule: &str| json!({ "deny": [rule] });
    refused(&run(&env, deny("Read(//<P>/secret.txt)"), &[], &["grep -r L1 ."]), &["grep -r L1 ."]);
    executed(&run(&env, deny("Read(//<P>/secret.txt)"), &[], &["grep -r L1 sub"]), &["grep -r L1 sub"]);
    for rule in ["Read(**/*.pem)", "Read(secret.txt)"] {
        refused(&run(&env, deny(rule), &[], &["grep -r L1 .", "rg L1"]), &["grep -r L1 .", "rg L1"]);
    }
    let commands = available(&["grep -r L1 .", "cat *.txt", "rg L1 ."]);
    executed(&run(&env, deny("Read(~/.ssh/**)"), &[], &commands), &commands);
}

/// 專案層設定的規則同樣適用。
#[test]
fn ac_304_20_project_rules() {
    let env = secret_project();
    env.put("<P>/.claude/settings.json", r#"{"permissions": {"deny": ["Read(./secret.txt)"]}}"#);
    let commands = ["grep -r L1 .", "cat *.txt"];
    refused(&run(&env, json!({}), &[], &commands), &commands);
}
