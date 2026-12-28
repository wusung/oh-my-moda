//! SA-348（REQ-311 批次 1b，裁決 12、E9）：互動模式未信任時外掛 hook 不執行；信任後執行；停用後同一會話仍執行、新會話不執行。
//! 信任對話框用 d114_support（真實 pty）；停用用 `-p` 與腳本化模型（模型的 Bash 執行 `ommd plugin disable`）。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use crate::d114_support::pty::Pty;
use crate::d114_support::{DIALOG, Sandbox};
use harness::Env;
use run::print;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 外掛目錄：Stop hook 建立 `e9-stop` 標記檔（經 `sb.mark`）。
fn plugin_in_sandbox(sb: &Sandbox) -> PathBuf {
    let root = sb.path("plugins/e9");
    sb.write("plugins/e9/.claude-plugin/plugin.json", &json!({"name": "e9"}).to_string());
    let hooks = json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": sb.touch("e9-stop")}]}]}});
    sb.write("plugins/e9/hooks/hooks.json", &hooks.to_string());
    root
}

/// E9 前半：未信任的互動模式對話框開著時，外掛 hook 不執行；信任後（對照組）執行。
#[test]
fn e9_untrusted_folder_runs_no_plugin_hook_until_trusted() {
    let sb = Sandbox::new();
    sb.repo("proj");
    let dir = plugin_in_sandbox(&sb).display().to_string();
    let mut pty = Pty::start(&sb, &["--plugin-dir", &dir, "hi"]);
    pty.wait_dialog(DIALOG);
    std::thread::sleep(Duration::from_secs(5));
    assert!(pty.running(), "{}", pty.text());
    assert!(sb.marks().is_empty(), "未信任時外掛 hook 不可執行：{:?}", sb.marks());
    assert_eq!(sb.hits(), 0, "未信任時不可送出模型請求");
    drop(pty);

    sb.trust(&["proj"]);
    let mut pty = Pty::start(&sb, &["--plugin-dir", &dir, "hi"]);
    pty.wait_until("外掛 Stop 的標記檔", |_| sb.mark("e9-stop").exists());
    assert!(sb.mark("e9-stop").exists(), "信任後外掛 hook 應執行：{}", pty.text());
    drop(pty);
}

// ---- 停用：`-p` 與腳本化模型 ----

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

/// 回傳 `-p` 輸出與收到的請求（POST 內容，依序）。
fn scripted(env: &Env, args: &[&str], replies: Vec<Value>) -> (run::Out, Vec<Value>) {
    let (requests, port) = crate::sa348_model::start(replies);
    let url = format!("http://127.0.0.1:{port}");
    let out = print(env, &[("OMMD_BASE_URL", url.as_str())], args);
    let seen = requests.lock().unwrap().clone();
    (out, seen)
}

/// 診斷用：壓成一行並截短（CI 摘要只保留含 assertion 的行，每行最多 300 字）。
fn one_line(text: &str, max: usize) -> String {
    let flat: String = text.chars().map(|c| if c == '\n' || c == '\r' { ' ' } else { c }).collect();
    flat.chars().take(max).collect()
}

/// 工具結果（tool_result）的文字，供診斷：請求中 `tool_result` 區塊的內容。
fn tool_results(requests: &[Value]) -> String {
    requests
        .iter()
        .flat_map(|r| r["messages"].as_array().cloned().unwrap_or_default())
        .filter_map(|m| m["content"].as_array().cloned())
        .flatten()
        .filter(|b| b["type"] == "tool_result")
        .map(|b| b["content"].to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn lines(path: &Path) -> usize {
    std::fs::read_to_string(path).unwrap_or_default().lines().count()
}

/// E9 後半：會話中停用外掛（模型的第一個 Bash 執行 `ommd plugin disable`），第二個 Bash 仍觸發 PreToolUse hook
/// （同一會話）；之後的新會話不觸發。
#[test]
fn e9_disable_keeps_the_running_session_and_new_sessions_skip_it() {
    let env = Env::new();
    let counter = env.path("e9-counter");
    let root = env.path("e9-disable-plugin");
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(root.join("hooks")).unwrap();
    std::fs::write(root.join(".claude-plugin/plugin.json"), json!({"name": "e9d"}).to_string()).unwrap();
    let hooks = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("echo x >> {}", counter.display())}]}]}});
    std::fs::write(root.join("hooks/hooks.json"), hooks.to_string()).unwrap();
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", root.to_str().unwrap()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    // 登錄名稱：本機路徑安裝以目錄名稱為 InstalledPlugin.name（manifest 的 name 只用於顯示與 hook 來源）。
    let disable = format!("{} plugin disable e9-disable-plugin", env!("CARGO_BIN_EXE_ommd"));
    let registry = env.path("home/.ommd/plugins/registry.json");
    let (got, requests) = scripted(&env, &[], vec![bash("t1", &disable), bash("t2", "true"), say("done")]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    // 診斷：停用指令的工具結果必須含「已停用」，否則下面的斷言失敗原因是指令沒有成功。
    let disable_result = requests.get(1).map(|r| r.to_string()).unwrap_or_default();
    assert_eq!(
        disable_result.contains("已停用"),
        true,
        "停用結果 {} ／登錄檔 {}",
        one_line(&tool_results(&requests), 150),
        one_line(&std::fs::read_to_string(&registry).unwrap_or_default(), 100)
    );
    assert_eq!(lines(&counter), 2, "同一會話：停用後第二個 Bash 仍觸發 hook（第一個 Bash 也觸發過）：{}", got.stderr);

    // 新會話必須實際呼叫 Bash：Bash 有執行（標記檔）後，計數仍為 2 才證明停用的外掛不觸發。
    let (got, requests) = scripted(&env, &[], vec![bash("t3", &format!("touch {}", env.path("work/e9-new").display())), say("done")]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert_eq!(env.path("work/e9-new").exists(), true, "新會話 Bash 執行結果 {} ／登錄檔 {}", one_line(&tool_results(&requests), 120), one_line(&std::fs::read_to_string(&registry).unwrap_or_default(), 100));
    assert_eq!(lines(&counter), 2, "新會話計數 ／登錄檔 {}", one_line(&std::fs::read_to_string(&registry).unwrap_or_default(), 150));
}
