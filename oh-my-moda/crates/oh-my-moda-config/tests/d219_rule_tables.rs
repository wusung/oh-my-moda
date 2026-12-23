//! D-219：REQ-153 FR-153-27～32 的表格逐格檢查，只用公開的 `evaluate_rules`。
//! 只判定、不執行；寫入目標與工作目錄的判定見 `permission_rules/bash/tests`。

use oh_my_moda_config::permission_rules::{evaluate_rules, RuleDecision};

fn rules(list: &[&str]) -> Vec<String> {
    list.iter().map(|r| r.to_string()).collect()
}

fn allowed(list: &[&str], command: &str) -> bool {
    matches!(evaluate_rules(&rules(list), &[], &[], "Bash", Some(command)), RuleDecision::Allow(_))
}

/// deny 與 ask 的結果必須相同。
fn hit(rule: &str, command: &str) -> bool {
    let deny = evaluate_rules(&[], &[], &rules(&[rule]), "Bash", Some(command));
    let ask = evaluate_rules(&[], &rules(&[rule]), &[], "Bash", Some(command));
    assert_eq!(matches!(deny, RuleDecision::Deny(_)), matches!(ask, RuleDecision::Ask(_)), "{command:?}");
    matches!(deny, RuleDecision::Deny(_))
}

/// 表中一列：（命令, allow `Bash(x *)` 是否放行）；deny `Bash(x *)` 一律要命中。
fn check(rows: &[(&str, bool)]) {
    for (command, allow) in rows {
        assert_eq!(allowed(&["Bash(x *)"], command), *allow, "allow {command:?}");
        assert!(hit("Bash(x *)", command), "deny {command:?}");
    }
}

#[test]
fn fr29_separators_and_control_structures() {
    check(&[
        ("x a && x b", true),
        ("x a || x b", true),
        ("x a; x b", true),
        ("x a | x b", true),
        ("x a |& x b", true),
        ("x a & x b", true),
        ("x a\nx b", true),
        ("x a && y", false),
        ("y || x a", false),
        ("y; x a", false),
        ("y | x a", false),
        ("y |& x a", false),
        ("y & x a", false),
        ("y\nx a", false),
        ("if true; then x a; fi", true),
        ("if y; then x a; fi", false),
        ("for i in a b; do x a; done", true),
        ("for i in a b; do x a; y; done", false),
        ("while false; do x a; done", true),
        ("while y; do x a; done", false),
        ("until true; do x a; done", true),
        ("[[ -n a ]] && x a", true),
        ("[ -n a ] && x a", true),
        ("! x a", true),
        ("! x a && ! y", false),
        // 迴圈變數會改變後面命令的環境
        ("for PATH in /evil; do x a; done", false),
        ("for i do x a; done", true),
    ]);
}

#[test]
fn fr29_substitutions_and_groups() {
    check(&[
        ("x $(x b)", false),
        ("x `x b`", false),
        ("x \"$(x b)\"", false),
        ("x <(x b)", false),
        ("x >(x b)", false),
        ("x <<E\n$(x b)\nE", false),
        ("x <<E\nplain\nE", false),
        ("x <<'E'\n$(y)\nE", true),
        ("x <<<w", true),
        ("(x a)", false),
        ("{ x a; }", false),
        ("case a in a) x a;; esac", false),
        ("f() { x a; }", false),
        ("function f { x a; }", false),
        ("coproc x a", false),
        ("select i in a; do x a; done", false),
    ]);
    for command in ["y $(x b)", "y `x b`", "y \"$(x b)\"", "y <(x b)", "y >(x b)", "y <<E\n$(x b)\nE", "y $(y $(x b))"] {
        assert!(hit("Bash(x *)", command), "{command:?}");
    }
}

#[test]
fn fr29_expansions_names_and_assignments() {
    check(&[
        ("x $FOO", false),
        ("x \"$FOO\"", false),
        ("x $1", false),
        ("x $?", false),
        ("x ${FOO}", false),
        ("x ${FOO:-a}", false),
        ("x $'a'", false),
        ("x {a,b}", false),
        ("x {1..3}", false),
        ("x $HOME \"$HOME/a\"", true),
        ("x $((1+2))", true),
        ("x $((FOO))", false),
        ("x '$FOO' '{a,b}'", true),
        ("x {} HEAD@{1}", true),
        ("'x' a", false),
        ("\"x\" a", false),
        ("\\x a", false),
        ("FOO=1; x a", false),
        ("FOO=1 && x a", false),
        ("exec x a", false),
        ("setsid x a", false),
    ]);
    // 變數不解析，但以原文比對
    assert!(!hit("Bash(x *)", "$X a"));
    assert!(!allowed(&["Bash(x *)", "Bash($X *)"], "$X a"));
    assert!(hit("Bash($X *)", "y; $X a"));
    assert!(hit("Bash(x $FOO)", "y; x \"$FOO\""));
    assert!(hit("Bash(x *)", "FOO=$(x a)"));
    assert!(hit("Bash(x *)", "a=($(x a))"));
    assert!(hit("Bash(x *)", "[[ -n $(x a) ]]"));
    // 規則指名 `eval`、`exec`、`setsid` 也不放行
    for name in ["eval", "exec", "setsid"] {
        assert!(!allowed(&[&format!("Bash({name} *)"), "Bash(x *)"], &format!("{name} x a")), "{name}");
        assert!(!allowed(&[&format!("Bash({name} *)"), "Bash(timeout *)"], &format!("timeout 5 {name} x a")), "{name}");
        assert!(hit(&format!("Bash({name} *)"), &format!("y; {name} x a")));
    }
}

#[test]
fn fr29_unparsable_and_long() {
    let long = format!("x {}", "a".repeat(10_000));
    for command in ["x 'a", "x \"a", "x a &&", "x a |", "x (a", "x $(a", "if true; then x a", long.as_str()] {
        assert!(!allowed(&["Bash(x *)"], command), "{command:?}");
        assert!(hit("Bash(x *)", command), "{command:?}");
        assert!(allowed(&["Bash"], command) && allowed(&["Bash(*)"], command) && allowed(&["Bash(**)"], command));
    }
    let limit = format!("x {}", "字".repeat(9_998));
    assert!(allowed(&["Bash(x *)"], &limit), "剛好 10,000 個字元");
    // 沒有 `*` 而且完全相同：放行，不受長度限制
    for command in [long.as_str(), "x $(cat f)", "(x a)", "x $FOO", "x a && y"] {
        assert!(allowed(&[&format!("Bash({command})")], command), "{command:?}");
    }
    assert!(!allowed(&["Bash(x a > f)"], "x a > f"), "寫入仍須核准");
}

/// FR-153-32：粗略切段，以及無法確認時的詢問。
#[test]
fn fr32_unparsable_commands() {
    for command in ["echo 'a; x b", "echo \"a && x b", "y ( ; x b", "echo 'a\nif true; then x b", "echo 'a; FOO=1 nice x b", "echo 'a $(x b"] {
        assert!(hit("Bash(x *)", command), "{command:?}");
    }
    let decide = |ask: &[&str], deny: &[&str]| evaluate_rules(&rules(&["Bash"]), &rules(ask), &rules(deny), "Bash", Some("echo 'a"));
    assert_eq!(decide(&[], &["Bash(x *)"]), RuleDecision::Ask("Bash(x *)".into()));
    assert_eq!(decide(&["Bash(x *)"], &["Edit(a)"]), RuleDecision::Ask("Bash(x *)".into()));
    assert_eq!(decide(&[], &["Edit(a)"]), RuleDecision::Allow("Bash".into()));
}

/// FR-153-30：（前綴, allow 是否去除）；deny、ask 一律去除。
#[test]
fn fr30_prefixes() {
    let rows = [
        ("timeout 5", true),
        ("timeout -k 1 5", true),
        ("timeout -s TERM --foreground 5s", true),
        ("timeout --kill-after=1 5", true),
        ("time", true),
        ("time -p", true),
        ("nice", true),
        ("nice -n 5", true),
        ("nice -5", true),
        ("nice --adjustment=5", true),
        ("nohup", true),
        ("stdbuf -oL", true),
        ("stdbuf -o L -e0", true),
        ("command", true),
        ("command -p", true),
        ("builtin", true),
        ("timeout 5 nice", true),
        ("nohup nice -n 5 timeout 5", true),
        ("xargs", true),
        ("xargs -n1", false),
        ("xargs -I {}", false),
        ("xargs -0 -P 4", false),
        ("env", false),
        ("env FOO=1", false),
        ("env -i -u A FOO=1", false),
        ("sudo", false),
        ("sudo -n", false),
        ("sudo -u root FOO=1", false),
        ("exec", false),
        ("exec -a n", false),
        ("setsid", false),
        ("setsid -w", false),
        ("time -o f", false),
        ("timeout --unknown 5", false),
        ("TZ=UTC", true),
        ("TERM=xterm", true),
        ("NO_COLOR=1", true),
        ("FORCE_COLOR=1", true),
        ("CI=1", true),
        ("NODE_ENV=test", true),
        ("RUST_LOG=debug", true),
        ("RUST_BACKTRACE=1", true),
        ("GOOS=linux", true),
        ("PYTHONUNBUFFERED=1", true),
        ("LANG=C.UTF-8", true),
        ("LC_ALL=C CI=1 nice", true),
        ("FOO=1", false),
        ("PATH=/x", false),
        ("LD_PRELOAD=x", false),
        ("LANG=$X", false),
        ("LANG='C'", false),
        ("LANG=a/b", false),
        ("CI=1 FOO=1", false),
    ];
    for (prefix, allow) in rows {
        let command = format!("{prefix} x a");
        assert_eq!(allowed(&["Bash(x *)"], &command), allow, "allow {command:?}");
        assert!(hit("Bash(x *)", &command), "deny {command:?}");
        // 去除之前的文字也比對
        assert!(hit(&format!("Bash({prefix} x *)"), &format!("y; {command}")), "{command:?}");
    }
    check(&[("/usr/bin/x a", false), ("nice /usr/bin/x a", false)]);
    assert!(hit("Bash(x *)", "/usr/bin/nice x a"));
    assert!(hit("Bash(x *)", "env -S 'x a'"));
    assert!(allowed(&["Bash(sudo x *)"], "sudo x a"), "規則指名 sudo");
    // 查詢不去除
    for query in ["command -v x a", "command -V x a"] {
        assert!(!allowed(&["Bash(x *)"], query) && !hit("Bash(x *)", query), "{query}");
    }
}

#[test]
fn builtins_without_side_effects_need_no_rule() {
    for free in ["pwd", "true", "false", ":", "echo a", "printf %s a", "test -n a", "[ a = b ]", "[[ -n a ]]"] {
        assert!(allowed(&["Bash(x *)"], &format!("{free} && x a")), "{free}");
        // 整個命令都不需要規則時維持原本的結果
        assert_eq!(evaluate_rules(&rules(&["Bash(x *)"]), &[], &[], "Bash", Some(free)), RuleDecision::Unmatched, "{free}");
    }
    for other in ["printf -v PATH a", "test -v 'a[$(y)]'", "[[ 'a[$(y)]' -eq 1 ]]", "cat a", "export A=1", "cd", "cd -", "cd ~", "cd $HOME", "cd a b", "/bin/echo a", "ec*o a"] {
        assert!(!allowed(&["Bash(x *)"], &format!("{other} && x a")), "{other}");
    }
}

/// `sh` 可能是 dash 或 bash，兩種解讀都要算。
#[test]
fn both_shell_readings_count() {
    for command in [
        "echo a &>/dev/null x b",
        "echo a &>>/dev/null x b",
        "echo $'\\'; x b #'",
        "echo \"$\\\n(x b)\"",
        "cat <<E\nE\\\n\nx b\nE",
        "cat <<EOF\nE\\\nOF\nx b\nEOF",
        "for i do x b; done",
        "echo \"`\\\"x\\\" b`\"",
    ] {
        assert!(hit("Bash(x *)", command), "deny {command:?}");
        assert!(!allowed(&["Bash(echo *)", "Bash(cat *)"], command), "allow {command:?}");
    }
}

#[test]
fn text_and_comments_are_not_commands() {
    for command in ["echo 'x a'", "echo b # x a", "echo x a", "cat <<'E'\nx a\n$(x a)\nE", "echo \"a; x b\"", "command -v x"] {
        assert!(!hit("Bash(x *)", command), "{command:?}");
    }
}

#[test]
fn compound_rules() {
    assert!(!allowed(&["Bash(a && b *)"], "a && b c"));
    assert!(allowed(&["Bash(a && b)"], "a && b"));
    assert!(hit("Bash(a && b *)", "a && b c"));
    assert!(hit("Bash(a && b)", "a && b"));
    assert!(hit("Bash(a > *)", "y; a > out"));
}
