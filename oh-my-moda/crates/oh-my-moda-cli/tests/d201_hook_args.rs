//! D-201 端到端驗收：command hook 的 `args` 不會傳入時警告。D-209 支援 `args` 後刪除本檔。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use harness::Env;
use run::{Out, print};
use serde_json::{Value, json};

fn args_warnings(out: &Out) -> Vec<&str> {
    out.stderr.lines().filter(|l| l.contains("does not support \"args\"")).collect()
}

/// 使用者檔在 `event` 有兩個 hook，都帶 `args`；hook 會建立 `hook-ran`。
fn run_with(event: &str, args: Option<Value>) -> (Env, String, Out) {
    let env = Env::new();
    let mut hook = json!({"type": "command", "command": format!("touch {}", env.path("hook-ran").display())});
    if let Some(args) = args {
        hook["args"] = args;
    }
    let path = env.user(&json!({"hooks": {event: [{"hooks": [hook, hook]}]}}));
    let out = print(&env, &[], &[]);
    (env, path, out)
}

fn check(event: &str) {
    let (env, path, out) = run_with(event, Some(json!(["D201-MARK"])));
    let want = format!(
        "warning: {path}: hooks.{event}: ommd does not support \"args\"; the arguments are not passed to the command. \
         Put them in \"command\" instead (2 hook(s))."
    );
    assert_eq!(args_warnings(&out), [want], "{}", out.stderr);
    assert!(!out.stderr.contains("D201-MARK") && !out.stdout.contains("does not support"), "{}", out.stderr);
    assert_eq!(out.code, Some(0));
    assert!(env.path("hook-ran").exists() && out.ran, "hook 與工具照常執行：{}", out.stderr);
}

#[test]
fn pre_tool_use_args_warn_and_the_hook_still_runs() {
    check("PreToolUse");
}

#[test]
fn stop_args_warn_and_the_hook_still_runs() {
    check("Stop");
}

#[test]
fn no_args_means_no_warning() {
    for event in ["PreToolUse", "Stop"] {
        for args in [None, Some(json!([]))] {
            let (env, _, out) = run_with(event, args);
            assert!(args_warnings(&out).is_empty(), "{event}: {}", out.stderr);
            assert!(env.path("hook-ran").exists(), "{event}: {}", out.stderr);
        }
    }
}
