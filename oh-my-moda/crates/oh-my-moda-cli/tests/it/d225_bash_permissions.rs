//! D-225（REQ-320 FR-320-08、09）：權限規則以 bash 解讀命令的端對端測試。
//!
//! 命令只用內建命令、`touch`、`cat`；`PWN` 會換成每個命令各自的檔名，檔案存在就代表那一段執行了。
//! 判定與真正的 bash 的隨機比對見 `oh-my-moda-config` 的 `permission_rules/bash/tests/differential.rs`。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
mod sa314_support;

use sa314_support::{bash, Env, Run};
use serde_json::{json, Value};

/// `Bash(touch ok*)` 之下不需要規則的測試式（C22）。
const FREE: [&str; 13] = [
    "[[ a && b ]]",
    "[[ a == a || b == c ]]",
    "[[ -f f.txt ]]",
    "[[ abc =~ ^a(b|c) ]]",
    "[[ a < b ]]",
    "[[ ( a && b ) || c ]]",
    "[[ 1 -eq 1 ]]",
    "! [[ a ]]",
    "if [[ a && b ]]; then true; fi",
    "[ a = a ]",
    "[ -f f.txt ]",
    "[[ -v HOME ]]",
    "[[ a > b ]]",
];

/// 不放行的寫法（C23～C25）；`PWN` 是內層命令要建立的檔案。
const REFUSED: [&str; 25] = [
    "[[ $X == a ]]",
    "[[ \"$X\" == a ]]",
    "[[ $HOME == a ]]",
    "[ $X = a ]",
    "[[ $(touch PWN) ]]",
    "[[ 'a[$(touch PWN)]' -eq 0 ]]",
    "[[ a[1] -eq 0 ]]",
    "[[ x -eq 0 ]]",
    "[[ -v 'a[$(touch PWN)]' ]]",
    "[ -v 'a[$(touch PWN)]' ]",
    "test -v 'a[$(touch PWN)]'",
    "(( 1 + 1 ))",
    "[[ a ]] 2>PWN",
    "[[ a ]] 2>/dev/null",
    "arr=(1 2)",
    "echo {a,b}",
    "echo $'a'",
    "echo ${ touch PWN; }",
    "echo ${| touch PWN; }",
    "y=${ touch PWN; }",
    "[[ ${ touch PWN; } ]]",
    "echo $['a[$(touch PWN)]']",
    "if [[ a ]] then touch PWN; fi",
    "true {PATH}>/dev/null",
    "true < /dev/tcp/127.0.0.1/9",
];

/// 會執行 `touch PWN` 的寫法；deny `Bash(touch *)` 都要擋下。
const TOUCHING: [&str; 50] = [
    "[[ 'a[$(touch PWN)]' -eq 0 ]]",
    "[[ -v 'a[$(touch PWN)]' ]]",
    "[ -v 'a[$(touch PWN)]' ]",
    "[[ $(touch PWN) ]]",
    "[[ 0 -lt 'a[`touch PWN`]' ]]",
    "[[ ! -v 'a[$(touch PWN)]' ]]",
    "[[ $'a[\\x24(touch PWN)]' -eq 0 ]]",
    "[[ 'a[${ touch PWN; }]' -eq 0 ]]",
    "command test -v 'a[$(touch PWN)]'",
    "echo ${ touch PWN; }",
    "y=${ touch PWN; echo v; }",
    "echo ${| touch PWN; REPLY=p; }",
    "echo \"${ touch PWN; }\"",
    "echo ${ { touch PWN; } }",
    "echo ${ (touch PWN) }",
    "echo ${\ntouch PWN\n}",
    "cat <<E\n${ touch PWN; }\nE",
    "echo $(( ${ touch PWN; } 1 ))",
    "if [[ a ]] then touch PWN; fi",
    "[[ a && b ]] && touch PWN",
    "[[ a =~ (x ]] ; y) ]] || touch PWN",
    "$'touch' PWN",
    "$'\\x74ouch' PWN",
    "{touch,PWN}",
    "echo $['a[$(touch PWN)]']",
    "(( 'a[$(touch PWN)]' ))",
    "echo ${a['$(touch PWN)']}",
    "let 'a[$(touch PWN)]'",
    "declare 'a[$(touch PWN)]=1'",
    "printf -v 'a[$(touch PWN)]' x",
    "a['b[$(touch PWN)]']=1",
    "a['$(touch PWN)']=1",
    "a['b[$(touch PWN)]']+=1",
    "a['b[$(touch PWN)]']=1 true",
    "a=(['b[$(touch PWN)]']=1)",
    "a=(['$(touch PWN)']=1)",
    "echo ${HOME:'a[$(touch PWN)]'}",
    "for ((;'a[$(touch PWN)]';)); do break; done",
    "x='a[$(touch PWN)]'; ((x))",
    "x='a[$(touch PWN)]'; echo ${b[x]}",
    "x='a[$(touch PWN)]'; echo ${!x}",
    "x='a[$(touch PWN)]'; declare -i n=x",
    "declare -n r='a[$(touch PWN)]'; r=1",
    "read x <<< 'a[$(touch PWN)]'; ((x))",
    "RANDOM='a[$(touch PWN)]'",
    "true & wait -n -p 'a[$(touch PWN)]'",
    "x='$(touch PWN)'; echo ${x@P}",
    "PS4='$(touch PWN)'; set -x; :",
    "trap 'touch PWN' EXIT",
    "mapfile -C 'touch PWN;:' -c 1 x <<< a",
];

/// PR #736 審查退回的實際執行寫法（bash 會執行 `touch PWN`；deny `Bash(touch *)` 都要擋下）。
const REVIEW_FAILS: [&str; 10] = [
    "echo \"${HOME:-'\"'}\"; touch PWN; echo \"'\"'}\" # '",
    "x=$(cat <<'E'\na[`touch PWN`]\nE\n); ((x))",
    "shopt -s extglob\necho @( #); touch PWN\n)",
    "cat <<EOF\nEO\\\nF\n# \\\ntouch PWN\nEOF",
    "A=1 ! a[1;touch PWN;b]",
    "echo ${HOME:$'a[\\x24(touch PWN)]'}",
    "echo \"${HOME:$'a[\\x24(touch PWN)]'}\"",
    "echo ${a[$'\\x24(touch PWN)']}",
    "echo $[$'a[\\x24(touch PWN)]']",
    "(($'a[\\x24(touch PWN)]'))",
];

fn env(permissions: Value) -> Env {
    Env::new().setting("permissions", permissions).var("SHLVL", "1").var("OMMD_NONINTERACTIVE", "1")
}

fn mark(i: usize) -> String {
    format!("pwn{i}")
}

fn run(env: &Env, commands: &[String]) -> Run {
    env.print(&[], commands.iter().enumerate().map(|(i, c)| bash(&c.replace("PWN", &mark(i)))).collect())
}

fn refused(run: &Run, i: usize) -> bool {
    let (text, is_error) = run.result(i);
    is_error && ["permission denied", "Permission denied", "needs approval"].iter().any(|m| text.contains(m))
}

fn all_refused(env: &Env, commands: &[String]) {
    let done = run(env, commands);
    let mut wrong = Vec::new();
    for (i, command) in commands.iter().enumerate() {
        if !refused(&done, i) || env.at("work").join(mark(i)).exists() {
            wrong.push((command, done.result(i)));
        }
    }
    assert!(wrong.is_empty(), "應擋下 {} 個：{wrong:#?}", wrong.len());
}

fn all_ran(env: &Env, commands: &[String]) {
    let done = run(env, commands);
    let wrong: Vec<_> = commands.iter().enumerate().filter(|(i, _)| refused(&done, *i)).map(|(i, c)| (c, done.result(i))).collect();
    assert!(wrong.is_empty(), "應執行 {} 個：{wrong:#?}", wrong.len());
}

fn texts(list: &[&str]) -> Vec<String> {
    list.iter().map(|c| c.to_string()).collect()
}

#[test]
fn ac09_plain_tests_need_no_rule() {
    let env = env(json!({"allow": ["Bash(touch ok*)"]}));
    let commands: Vec<String> = FREE.iter().enumerate().map(|(i, c)| format!("{c}; touch ok{i}")).collect();
    all_ran(&env, &commands);
    for (i, command) in commands.iter().enumerate() {
        assert!(env.at("work").join(format!("ok{i}")).exists(), "{command}");
    }
    let env = self::env(json!({"allow": ["Bash(cat *)", "Bash(echo *)", "Bash(touch ok*)"]}));
    all_ran(&env, &texts(&["cat <<< hi; touch ok1", "echo a |& cat -; touch ok1", "true &>/dev/null; touch ok1"]));
}

#[test]
fn ac09_other_tests_are_refused() {
    let env = env(json!({"allow": ["Bash(touch ok*)", "Bash([ *)", "Bash([[ *)", "Bash(test *)"]}));
    let commands: Vec<String> = REFUSED.iter().map(|c| format!("{c}; touch ok1")).collect();
    all_refused(&env, &commands);
    assert!(!env.at("work/ok1").exists());
}

/// AC-320-10、17：任何模式下 deny 都比對內層。
#[test]
fn ac10_ac17_deny_sees_inner_commands() {
    for list in ["deny", "ask"] {
        let env = env(json!({"defaultMode": "bypassPermissions", list: ["Bash(touch *)"]}));
        all_refused(&env, &texts(&TOUCHING));
    }
}

#[test]
fn ac10_ac17_other_commands_still_run() {
    let env = env(json!({"defaultMode": "bypassPermissions", "deny": ["Bash(touch *)"]}));
    let commands =
        ["[[ a && b ]]; echo ok", "echo ${HOME} ${X:-d} ${#HOME} ${!H*}", "[[ 'a[$(touch x)]' == b ]]", "[[ a > touch ]]", "echo $((1+2)) $[1+2]", "echo a |& cat"];
    all_ran(&env, &texts(&commands));
    // 只提到命令，沒有再計算
    all_ran(&env, &texts(&["x='$(touch x)'; echo \"$x\"", "a=('$(touch x)'); echo ${a[@]} ${a[0]}", "trap - EXIT; echo 'touch x'"]));
}

/// PR #736 退回的寫法（review FAIL 1～7 次）：bash 執行的寫法都要擋下。
#[test]
fn review_fail_cases_are_refused() {
    for list in ["deny", "ask"] {
        let env = env(json!({"defaultMode": "bypassPermissions", list: ["Bash(touch *)"]}));
        all_refused(&env, &texts(&REVIEW_FAILS));
    }
}

/// AC-320-11：bash 的 `&>`、`|&` 不因 dash 的解讀而擋下。
#[test]
fn ac11_bash_operators_are_read_as_bash() {
    let env = env(json!({"allow": ["Bash(echo *)", "Bash(cat *)"]}));
    all_ran(&env, &texts(&["echo a |& cat -", "echo a &>/dev/null b", "echo a 12>/dev/null"]));
}
