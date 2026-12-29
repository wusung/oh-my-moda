//! SA-348（REQ-311 批次 4）：Stop hook 的腳本檔不存在時只警告、不擋下；PreToolUse 仍一律擋下。
//! 由 sa348_install.rs 取來 `plugin`、`command_hook`、`scripted` 輔助函式；HOME 用隔離環境，
//! 模型用本機 stub。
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
use std::path::{Path, PathBuf};

/// 建立外掛目錄 `env/<dir>`，manifest 名稱為 `name`，`hooks` 寫入 hooks/hooks.json。
fn plugin(env: &Env, dir: &str, name: &str, hooks: Option<Value>) -> PathBuf {
    let root = env.path(dir);
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    std::fs::write(root.join(".claude-plugin/plugin.json"), json!({"name": name}).to_string()).unwrap();
    if let Some(hooks) = hooks {
        std::fs::create_dir_all(root.join("hooks")).unwrap();
        std::fs::write(root.join("hooks/hooks.json"), hooks.to_string()).unwrap();
    }
    root
}

/// `event` 下一個 command hook。
fn command_hook(event: &str, command: &str) -> Value {
    json!({"hooks": {event: [{"hooks": [{"type": "command", "command": command}]}]}})
}

fn bash(id: &str, command: &str) -> Value {
    message(json!([{"type": "tool_use", "id": id, "name": "bash", "input": {"command": command}}]), "tool_use")
}
fn say(text: &str) -> Value {
    message(json!([{"type": "text", "text": text}]), "end_turn")
}
fn message(content: Value, stop: &str) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
}

/// 依序回覆 `replies` 的模型；回傳 `-p` 輸出與收到的請求。
fn scripted(env: &Env, args: &[&str], replies: Vec<Value>) -> (Out, Vec<Value>) {
    let (requests, port) = crate::sa348_model::start(replies);
    let url = format!("http://127.0.0.1:{port}");
    let out = print(env, &[("OMMD_BASE_URL", url.as_str())], args);
    let seen = requests.lock().unwrap().clone();
    (out, seen)
}

/// 不存在的腳本路徑（放在隔離 HOME 的暫存目錄內）。
fn missing(env: &Env) -> PathBuf {
    env.path("missing/x.py")
}

/// #1：外掛 `Stop`，`python3 <不存在>` → 只收到 1 次模型請求，stderr 有 `Stop hook failed` 警告。
#[test]
fn t1_plugin_stop_missing_script_warns_and_continues() {
    let env = Env::new();
    let root = plugin(&env, "t1", "t1", Some(command_hook("Stop", &format!("python3 {}", missing(&env).display()))));
    let (out, requests) = scripted(&env, &["--plugin-dir", root.to_str().unwrap()], vec![say("done")]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(requests.len(), 1, "模型只應收到 1 次請求：{}", requests.len());
    assert!(
        out.stderr.contains("Stop hook failed"),
        "stderr 應有 Stop hook failed 警告：{}",
        out.stderr
    );
}

/// #2：設定檔 `Stop`，同上。
#[test]
fn t2_settings_stop_missing_script_warns_and_continues() {
    let env = Env::new();
    env.user(&json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": format!("python3 {}", missing(&env).display())}]}]}}));
    let (out, requests) = scripted(&env, &[], vec![say("done")]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(requests.len(), 1, "模型只應收到 1 次請求：{}", requests.len());
    assert!(
        out.stderr.contains("Stop hook failed"),
        "stderr 應有 Stop hook failed 警告：{}",
        out.stderr
    );
}

/// #3：對照——外掛 `Stop` 第一次印 `keep going` 到 stderr 後 exit 2，第二次 exit 0。
/// 模型收到 2 次請求，第 2 次含 `keep going`。
#[test]
fn t3_stop_keep_going_then_exit0() {
    let env = Env::new();
    let flag = env.path("t3-flag");
    let script = format!(
        "if [ -f {} ]; then exit 0; else touch {}; echo keep going >&2; exit 2; fi",
        flag.display(),
        flag.display()
    );
    let root = plugin(&env, "t3", "t3", Some(command_hook("Stop", &script)));
    let (out, requests) = scripted(&env, &["--plugin-dir", root.to_str().unwrap()], vec![say("done"), say("done2")]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(requests.len(), 2, "模型應收到 2 次請求：{}", requests.len());
    assert!(
        requests[1].to_string().contains("keep going"),
        "第 2 次請求應含 keep going：{}",
        requests[1]
    );
}

/// #4：`Stop`，stdout 有文字、stderr 為 `No such file`、第一次 exit 2 → 仍擋下，模型收到 2 次請求。
#[test]
fn t4_stop_stdout_text_still_blocks() {
    let env = Env::new();
    // 第一次：stdout 有文字、stderr 含 `No such file`、exit 2；第二次 exit 0，避免一直擋下。
    let flag = env.path("t4-flag");
    let script = format!("[ -f {0} ] && exit 0; touch {0}; echo hi; python3 {1}; exit 2", flag.display(), missing(&env).display());
    let root = plugin(&env, "t4", "t4", Some(command_hook("Stop", &script)));
    let (out, requests) = scripted(&env, &["--plugin-dir", root.to_str().unwrap()], vec![say("done"), say("done2")]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(requests.len(), 2, "仍擋下時模型應收到 2 次請求：{}", requests.len());
    assert!(requests[1].to_string().contains("No such file"), "擋下的理由應為 stderr：{}", requests[1]);
}

/// #5：外掛 `PreToolUse`，`python3 <不存在>`，模型呼叫 bash 建立標記檔 → 標記檔不存在，工具結果含 `hook error`。
#[test]
fn t5_pretooluse_missing_script_blocks_and_reports_hook_error() {
    let env = Env::new();
    let flag = env.path("t5-flag");
    let root = plugin(
        &env,
        "t5",
        "t5",
        Some(command_hook("PreToolUse", &format!("python3 {}", missing(&env).display()))),
    );
    let (out, requests) = scripted(
        &env,
        &["--plugin-dir", root.to_str().unwrap()],
        vec![bash("t1", &format!("touch {}", flag.display())), say("done")],
    );
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(!flag.exists(), "PreToolUse 擋下時標記檔不應建立：{}", out.stderr);
    assert!(
        requests.len() >= 2 && requests[1].to_string().contains("hook error"),
        "工具結果應含 hook error：{}",
        requests.get(1).map(Value::to_string).unwrap_or_default()
    );
}

/// #6：對照 #5——同一情境，hook 改為 `true` → 標記檔存在。
#[test]
fn t6_pretooluse_true_runs_bash() {
    let env = Env::new();
    let flag = env.path("t6-flag");
    let root = plugin(&env, "t6", "t6", Some(command_hook("PreToolUse", "true")));
    let (out, requests) = scripted(
        &env,
        &["--plugin-dir", root.to_str().unwrap()],
        vec![bash("t1", &format!("touch {}", flag.display())), say("done")],
    );
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(flag.exists(), "PreToolUse exit 0 時 Bash 應執行：{}", out.stderr);
    assert!(requests.len() >= 2, "應有第二個請求：{}", requests.len());
}

/// #7：兩個 `Stop` hook：第一個腳本遺失，第二個建立標記檔 → 標記檔存在。
#[test]
fn t7_two_stop_hooks_first_missing_second_runs() {
    let env = Env::new();
    let flag = env.path("t7-flag");
    let missing_script = format!("python3 {}", missing(&env).display());
    let touch_script = format!("touch {}", flag.display());
    let hooks = json!({"hooks": {"Stop": [{"hooks": [
        json!({"type": "command", "command": missing_script}),
        json!({"type": "command", "command": touch_script}),
    ]}]}});
    let root = plugin(&env, "t7", "t7", Some(hooks));
    let (out, requests) = scripted(&env, &["--plugin-dir", root.to_str().unwrap()], vec![say("done")]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(flag.exists(), "第一個腳本遺失時第二個 Stop hook 應繼續執行：{}", out.stderr);
    let _ = requests;
}
