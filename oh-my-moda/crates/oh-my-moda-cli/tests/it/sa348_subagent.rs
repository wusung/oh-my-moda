//! SA-348（REQ-311 批次 1b，E8）：子代理內的工具呼叫觸發外掛 hook；`.zip` 外掛的腳本在子代理中執行；
//! 同名外掛只執行命令列指定的那一個（先載入者）。模型以 d214 stub 依序回覆，並保留請求內容。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use crate::d214_support::stub::{Reply, Stub};
use harness::Env;
use run::{Out, print};
use serde_json::{Value, json};
use std::io::Write;
use std::path::PathBuf;

fn message(content: Value, stop: &str) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
}
fn bash(id: &str, command: &str) -> Value {
    message(json!([{"type": "tool_use", "id": id, "name": "bash", "input": {"command": command}}]), "tool_use")
}
/// 主代理呼叫 Agent 工具（子代理）。
fn agent(id: &str) -> Value {
    message(
        json!([{"type": "tool_use", "id": id, "name": "Agent", "input": {"description": "d", "prompt": "run one command"}}]),
        "tool_use",
    )
}
fn say(text: &str) -> Value {
    message(json!([{"type": "text", "text": text}]), "end_turn")
}

fn scripted(env: &Env, args: &[&str], replies: Vec<Value>) -> (Out, Vec<Value>) {
    let (stub, port) = Stub::start(replies.into_iter().map(|r| Reply::Whole(r.to_string())).collect());
    let url = format!("http://127.0.0.1:{port}");
    let out = print(env, &[("OMMD_BASE_URL", url.as_str())], args);
    (out, stub.requests())
}

/// 外掛目錄：PreToolUse 的 hooks 檔與 manifest 名稱。
fn plugin(env: &Env, dir: &str, name: &str, hooks: Value) -> PathBuf {
    let root = env.path(dir);
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(root.join("hooks")).unwrap();
    std::fs::write(root.join(".claude-plugin/plugin.json"), json!({"name": name}).to_string()).unwrap();
    std::fs::write(root.join("hooks/hooks.json"), hooks.to_string()).unwrap();
    root
}

/// PreToolUse、matcher 為 `Bash`：主代理的 Agent 呼叫不觸發，只有子代理的 Bash 會觸發（避免誤判）。
fn pre_tool(command: &str) -> Value {
    json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]}})
}

/// 子代理的 Bash 觸發外掛的 PreToolUse（matcher 為 Bash，主代理的 Agent 呼叫不觸發）。
/// exit 2：子代理的 Bash 被擋下，理由送進子代理；exit 0（對照組）：子代理的 Bash 照常建立檔案。
/// 子代理確實執行過：子代理的第一個請求含 prompt，主代理最後的請求含 Agent 結果 `sub-done`。
#[test]
fn e8_subagent_tool_call_triggers_plugin_hook() {
    for (exit, blocked) in [(2, true), (0, false)] {
        let env = Env::new();
        let flag = env.path(&format!("e8-flag-{exit}"));
        let sub_file = env.path(&format!("e8-sub-bash-{exit}"));
        let root = plugin(&env, &format!("e8-sub-{exit}"), &format!("e8sub{exit}"), pre_tool(&format!("touch {}; exit {exit}", flag.display())));
        let (got, requests) = scripted(
            &env,
            &["--plugin-dir", root.to_str().unwrap()],
            vec![agent("a1"), bash("s1", &format!("touch {}", sub_file.display())), say("sub-done"), say("main-done")],
        );
        assert_eq!(got.code, Some(0), "exit {exit}: {}", got.stderr);
        assert!(requests.len() >= 4, "exit {exit}：應有子代理與主代理的請求");
        assert!(requests[1].to_string().contains("run one command"), "exit {exit}：子代理應已啟動");
        assert!(requests.last().unwrap().to_string().contains("sub-done"), "exit {exit}：主代理應收到子代理結果");
        assert!(flag.exists(), "exit {exit}：子代理的工具呼叫應觸發外掛 hook：{}", got.stderr);
        if blocked {
            assert!(!sub_file.exists(), "exit 2 應擋下子代理的 Bash");
            assert!(requests[2].to_string().contains("hook error"), "擋下理由應送進子代理：{}", requests[2]);
        } else {
            assert!(sub_file.exists(), "對照組：exit 0 時子代理的 Bash 應執行");
            assert!(!requests[2].to_string().contains("hook error"), "對照組不應有擋下理由");
        }
    }
}

/// `.zip` 外掛的腳本在子代理中執行（解壓縮目錄在子代理中仍存在）。
#[test]
fn e8_zip_plugin_script_runs_inside_subagent() {
    let env = Env::new();
    let flag = env.path("e8-zip-flag");
    let zip_path = env.path("e8zip.zip");
    let file = std::fs::File::create(&zip_path).unwrap();
    let mut zw = zip::ZipWriter::new(file);
    let exec = zip::write::SimpleFileOptions::default().unix_permissions(0o755);
    let plain = zip::write::SimpleFileOptions::default().unix_permissions(0o644);
    zw.start_file("hooks/hooks.json", plain).unwrap();
    zw.write_all(pre_tool(r#""${CLAUDE_PLUGIN_ROOT}"/run.sh"#).to_string().as_bytes()).unwrap();
    zw.start_file("run.sh", exec).unwrap();
    zw.write_all(format!("#!/bin/sh\ntouch {}\nexit 0\n", flag.display()).as_bytes()).unwrap();
    zw.finish().unwrap();
    let (got, requests) = scripted(
        &env,
        &["--plugin-dir", zip_path.to_str().unwrap()],
        vec![agent("a1"), bash("s1", "true"), say("sub-done"), say("main-done")],
    );
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(requests[1].to_string().contains("run one command"), "子代理應已啟動");
    assert!(requests.last().unwrap().to_string().contains("sub-done"), "主代理應收到子代理結果");
    assert!(flag.exists(), "子代理中 .zip 外掛的腳本應執行：{}", got.stderr);
}

/// 同名外掛：命令列指定的（先載入）執行，已安裝的（同名）不執行。
#[test]
fn e8_same_name_plugin_runs_only_the_first_loaded() {
    let env = Env::new();
    let counter = env.path("e8-same-counter");
    let installed = plugin(&env, "e8-inst", "e8same", pre_tool(&format!("echo inst >> {}", counter.display())));
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", installed.to_str().unwrap()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let explicit = plugin(&env, "e8-cmd", "e8same", pre_tool(&format!("echo cmd >> {}", counter.display())));
    let (got, _requests) = scripted(&env, &["--plugin-dir", explicit.to_str().unwrap()], vec![bash("t1", "true"), say("done")]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert_eq!(std::fs::read_to_string(&counter).unwrap_or_default(), "cmd\n", "只執行命令列指定的那一個：{}", got.stderr);
}
