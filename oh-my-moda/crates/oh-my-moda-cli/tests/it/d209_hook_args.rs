//! D-209（REQ-311 FR-311-08、AC-311-07 的設定檔部分）端到端驗收：command hook 的 `args`。
//!
//! HOME 與專案都是 tempdir，模型是本機 stub，金鑰皆為假值。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;

use harness::{Env, Run};
use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

const AUTO: &[&str] = &["--permission-prompts", "auto"];

/// 把收到的參數寫到腳本旁的 `argv`；第一個參數是 `--deny` 時以 exit 2 擋下。
const GUARD: &str = r#"#!/bin/sh
cat >/dev/null
{ echo "$#"; for a in "$@"; do printf '[%s]\n' "$a"; done; } > "$(dirname "$0")/argv"
[ "$1" = --deny ] && { echo denied-by-args >&2; exit 2; }
exit 0
"#;

/// 由另一個程序寫檔：測試程序同時 fork 時若持有寫入 fd，直接執行會遇到 ETXTBSY。
fn script(env: &Env, rel: &str, body: &str) -> String {
    let path = env.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut child = Command::new("sh")
        .args(["-c", r#"cat > "$1" && chmod 755 "$1""#, "sh"])
        .arg(&path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(body.as_bytes()).unwrap();
    assert!(child.wait().unwrap().success());
    path.to_str().unwrap().to_string()
}

fn print(env: &Env, args: &[&str]) -> Run {
    let mut cmd = env.command();
    cmd.env("OMMD_TRUST_WORKSPACE", "1");
    env.print_with(cmd, args)
}

fn pre_tool(hooks: Value) -> Value {
    json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": hooks}]}})
}

fn argv(env: &Env, dir: &str) -> Option<String> {
    std::fs::read_to_string(env.path(dir).join("argv")).ok()
}

/// L2：以參數要求擋下時，命令沒有執行；參數不同時照常執行。
#[test]
fn pre_tool_use_guard_denies_by_args() {
    for (args, ran) in [(json!(["--deny", "a b"]), false), (json!(["--allow", "a b"]), true)] {
        let env = Env::new();
        let guard = script(&env, "guard.sh", GUARD);
        env.user(&pre_tool(json!([{"type": "command", "command": guard, "args": args}])));
        let run = print(&env, AUTO);
        assert_eq!(run.ran, ran, "{args}: {}", run.stderr);
        assert!(!run.stderr.contains("does not support \"args\""), "D-201 的暫時警告應已移除：{}", run.stderr);
        assert_eq!(argv(&env, "").unwrap(), format!("2\n[{}]\n[a b]\n", args[0].as_str().unwrap()));
    }
}

/// L1：參數原樣收到；只代換 `${CLAUDE_PROJECT_DIR}`（會話起始目錄），代換後仍是一個參數。
#[test]
fn args_arrive_verbatim_and_only_project_dir_is_substituted() {
    let env = Env::new();
    let work = env.path("my work; $(touch evil)");
    std::fs::create_dir_all(&work).unwrap();
    script(&env, "my work; $(touch evil)/guard.sh", GUARD);
    let args = json!(["x y", "$HOME", ";", "", "p=${CLAUDE_PROJECT_DIR}/a", "$CLAUDE_PROJECT_DIR", "${HOME}"]);
    env.user(&pre_tool(json!([{"command": "${CLAUDE_PROJECT_DIR}/guard.sh", "args": args}])));
    let mut cmd = env.command();
    cmd.env("OMMD_TRUST_WORKSPACE", "1").env("CLAUDE_PROJECT_DIR", "/inherited").current_dir(&work);
    let run = env.print_with(cmd, AUTO);
    assert!(run.ran, "{}", run.stderr);
    let want = format!(
        "7\n[x y]\n[$HOME]\n[;]\n[]\n[p={}/a]\n[$CLAUDE_PROJECT_DIR]\n[${{HOME}}]\n",
        work.display()
    );
    assert_eq!(argv(&env, "my work; $(touch evil)").unwrap(), want);
    assert!(!work.join("evil").exists());
}

/// L1：`args: []` 不經 shell，含空白與 `;` 的路徑可直接執行；同一路徑不設 `args` 時由 shell 解讀而失敗。
#[test]
fn empty_args_run_without_a_shell() {
    let env = Env::new();
    let guard = script(&env, "a b;$HOME/guard.sh", GUARD);
    env.user(&pre_tool(json!([{"command": guard, "args": [], "onFailure": "block"}])));
    let run = print(&env, AUTO);
    assert!(run.ran, "{}", run.stderr);
    assert_eq!(argv(&env, "a b;$HOME").unwrap(), "0\n");

    let env = Env::new();
    let guard = script(&env, "a b;$HOME/guard.sh", GUARD);
    env.user(&pre_tool(json!([{"command": guard, "onFailure": "block"}])));
    assert!(!print(&env, AUTO).ran);
}

/// L2：`Stop` hook 以參數要求繼續，模型多回答一次。
#[test]
fn stop_hook_continues_by_args() {
    let body = r#"#!/bin/sh
cat >/dev/null
[ "$1" = "keep going" ] && mkdir "$2" 2>/dev/null && echo '{"decision":"block","reason":"more"}'
exit 0
"#;
    for (word, last) in [("keep going", "reply-3"), ("stop", "reply-2")] {
        let env = Env::new();
        let hook = script(&env, "stop.sh", body);
        let once = env.path("once");
        env.user(&json!({"hooks": {"Stop": [{"hooks": [{"command": hook, "args": [word, once]}]}]}}));
        let run = print(&env, AUTO);
        assert!(run.stdout.trim_end().ends_with(last), "{word}: {}\n{}", run.stdout, run.stderr);
    }
}

/// L3：型別錯誤時 hook 不執行並警告（不含內容）；預設放行，`"block"` 時擋下；同檔其他 hook 照常執行。
#[test]
fn invalid_args_never_run_the_bare_command() {
    let cases = [json!("--D209-MARK"), json!({"D209-MARK": 1}), json!(["D209-MARK", 1]), Value::Null];
    for args in cases {
        for block in [false, true] {
            let env = Env::new();
            let guard = script(&env, "guard.sh", GUARD);
            let other = json!({"command": format!("touch '{}'", env.path("other").display())});
            let mut bad = json!({"command": guard, "args": args});
            if block {
                bad["onFailure"] = json!("block");
            }
            env.user(&pre_tool(json!([other, bad])));
            let run = print(&env, AUTO);
            assert_eq!(run.ran, !block, "{args}: {}", run.stderr);
            assert_eq!(argv(&env, ""), None, "{args}: 不得只執行 command");
            assert!(env.path("other").exists(), "{args}: {}", run.stderr);
            let warnings: Vec<&str> = run.stderr.lines().filter(|l| l.contains("hooks.PreToolUse：args")).collect();
            assert_eq!(warnings.len(), 1, "{args}: {}", run.stderr);
            assert!(!run.stderr.contains("D209-MARK"), "{}", run.stderr);
        }
    }
}

/// L3：同一個設定檔的 `permissions` 照常生效（`allow` 讓 Bash 不經詢問執行）。
#[test]
fn invalid_args_keep_permissions_of_the_same_file() {
    for (allow, ran) in [(json!(["Bash"]), true), (json!([]), false)] {
        let env = Env::new();
        let mut settings = pre_tool(json!([{"command": "true", "args": "x"}]));
        settings["permissions"] = json!({"allow": allow});
        env.user(&settings);
        let run = print(&env, &[]);
        assert_eq!(run.ran, ran, "{allow}: {}", run.stderr);
    }
}

/// L4：直接執行的 hook 不繼承金鑰，一般變數照常傳入。只記錄變數名稱。
#[test]
fn direct_hooks_do_not_inherit_credentials() {
    let env = Env::new();
    let names = env.path("names");
    let args = json!(["-c", "env | cut -d= -f1 > \"$1\"", "sh", names]);
    env.user(&pre_tool(json!([{"command": "sh", "args": args}])));
    let mut cmd = env.command();
    cmd.env("D209_PLAIN", "1").env("OMMD_TRUST_WORKSPACE", "1");
    let keys = ["OMMD_AUTH_TOKEN", "ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY", "MODA_API_KEY", "OMMD_REMOTE_KEY", "MCP_CLIENT_SECRET"];
    for key in keys {
        cmd.env(key, "d209-fake");
    }
    let run = env.print_with(cmd, AUTO);
    let names = std::fs::read_to_string(names).unwrap_or_else(|e| panic!("hook 沒有執行（{e}）：{}", run.stderr));
    let names: Vec<&str> = names.lines().collect();
    assert!(names.contains(&"D209_PLAIN"), "{names:?}");
    for key in keys.iter().chain(&["OMMD_TRUST_WORKSPACE"]) {
        assert!(!names.contains(key), "{key} 傳入 hook");
    }
}
