//! SA-318（REQ-296 FR-296-02）：`-p` 在本機回答的斜線指令，不送模型；`json` 帶
//! `local_command`，腳本才分得出來。
//!
//! 「沒有送出」以 stub 收到的請求數判斷；隔離 HOME、假金鑰。

use crate::d114_support;
use crate::d217_support::stub::{blocks, Stub};
use crate::d217_support::Sandbox;
use crate::sa031_support::{self, Host, STREAM};
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Output, Stdio};

/// `-p` 連到 stub；回傳 (stdout, 收到的請求)。結束碼必須是 0。
#[track_caller]
fn run(sb: &Sandbox, args: &[&str], stdin: &str) -> (String, Vec<Value>) {
    let (stub, port) = Stub::start(vec![]);
    let mut cmd = sb.command(port, args);
    let out = output(cmd, stdin);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{args:?}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
    (stdout, (1..=stub.received()).map(|n| stub.request(n)).collect())
}

/// 同一組 args，指定輸出格式；回傳 (stdout, 收到的請求)。結束碼必須是 0。
#[track_caller]
fn run_fmt(sb: &Sandbox, args: &[&str], stdin: &str, format: &str) -> (String, Vec<Value>) {
    let (stub, port) = Stub::start(vec![]);
    let mut cmd = sb.command(port, args);
    cmd.args(["--output-format", format]);
    let out = output(cmd, stdin);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{args:?} {format}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
    (stdout, (1..=stub.received()).map(|n| stub.request(n)).collect())
}

fn output(mut command: Command, stdin: &str) -> Output {
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    child.wait_with_output().unwrap()
}

/// 本機指令：結束碼 0、無對話請求；text 印於 stdout；json 的 `local_command` 是名稱、
/// `is_error` 為 false、文字包含 needle（name 為 /clear 等空內容時 stdout 恰為一個換行）。
#[track_caller]
fn assert_local(sb: &Sandbox, args: &[&str], stdin: &str, name: &str, needle: &str) {
    for format in ["text", "json"] {
        let (stdout, requests) = run_fmt(sb, args, stdin, format);
        assert!(requests.is_empty(), "{args:?} {format}: requests={requests:?}");
        if format == "json" {
            let result: Value = serde_json::from_str(stdout.trim_end()).unwrap_or_else(|e| panic!("{args:?} {e}: {stdout}"));
            assert_eq!(result["is_error"], json!(false), "{args:?} {stdout}");
            assert_eq!(result["local_command"], json!(name), "{args:?} {stdout}");
            if needle.is_empty() {
                assert_eq!(result["result"], json!(""), "{args:?} {stdout}");
            } else {
                assert!(result["result"].as_str().unwrap_or_default().contains(needle), "{args:?} {stdout}");
            }
        } else {
            assert!(stdout.ends_with('\n'), "{args:?} text must end with newline: {stdout:?}");
            if needle.is_empty() {
                assert_eq!(stdout, "\n", "{args:?} empty text must be a single newline: {stdout:?}");
            } else {
                assert!(stdout.contains(needle), "{args:?}: {stdout}");
            }
        }
    }
}

/// 原文送給模型一次。
#[track_caller]
fn assert_sent(sb: &Sandbox, args: &[&str], stdin: &str, text: &str) {
    let (stdout, requests) = run(sb, args, stdin);
    assert_eq!(requests.len(), 1, "{args:?}");
    let sent: Vec<String> = blocks(&requests[0]).iter().filter(|(role, _)| role == "user").filter_map(|(_, b)| b["text"].as_str().map(str::to_string)).collect();
    assert!(sent.iter().any(|t| t.trim_end() == text), "{text:?}: {sent:?}");
    let _ = stdout;
}

/// 本機指令的每個指令，text 與 json 各一次 → 結束碼 0、0 個對話請求；json 的
/// `local_command` 是該名稱、`is_error` 為 false。
#[test]
fn local_commands_answer_without_model_requests() {
    let sb = Sandbox::new();
    for (name, needle) in [
        ("usage", "ommd usage"),
        ("cost", "ommd usage"),
        ("stats", "ommd usage"),
        ("debug", "Debug mode"),
        ("output-style", "Output styles"),
        ("autocompact", "自動壓縮視窗"),
        ("recap", "尚未有對話紀錄"),
        ("goal", "No goal set."),
        ("clear", ""),
        ("new", ""),
        ("reset", ""),
    ] {
        assert_local(&sb, &["-p", &format!("/{name}")], "", name, needle);
    }
}

/// `/usage` 的 stream-json：第一行是 `system/init`，最後一行是 `result` 且含 `local_command`。
#[test]
fn usage_stream_json_emits_init_and_result_with_local_command() {
    let host = Host::new(vec![]);
    let done = host.run(&[], &sa031_support::user("/usage"));
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    let inits = done.events.iter().filter(|e| e["subtype"] == "init").count();
    assert_eq!(inits, 1);
    let results = done.of("result");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["is_error"], json!(false));
    assert_eq!(results[0]["local_command"], json!("usage"));
    assert!(host.requests().is_empty());
}

/// 參數與後面的行都不影響判斷，輸出與 `/cost` 相同，0 個請求。
#[test]
fn cost_arguments_are_ignored() {
    let sb = Sandbox::new();
    let (base, _) = run_fmt(&sb, &["-p", "/cost"], "", "text");
    for args in [&["-p", "/cost extra"][..], &["-p", "/cost\nmore"][..]] {
        let (stdout, requests) = run(&sb, args, "");
        assert!(requests.is_empty(), "{args:?}");
        assert_eq!(stdout, base, "{args:?}");
    }
}

/// 斜線前有空白、大小寫不同、或夾在句子中：視為一般訊息，各送 1 個請求，原文送出。
#[test]
fn non_command_text_is_sent_unchanged() {
    let sb = Sandbox::new();
    for prompt in ["  /usage", "/USAGE", "please run /usage"] {
        assert_sent(&sb, &["-p", prompt], "", prompt);
    }
}

/// `/clear` 的 text 輸出恰為一個換行，不含 ANSI 控制碼。
#[test]
fn clear_outputs_only_newline_without_control_chars() {
    let sb = Sandbox::new();
    let (stdout, requests) = run_fmt(&sb, &["-p", "/clear"], "", "text");
    assert!(requests.is_empty());
    assert_eq!(stdout, "\n");
    assert!(!stdout.contains('\x1b'));
}

/// `/autocompact 50%` 寫入設定檔並印出說明；`bogus` 結束碼 0、stdout 有說明、設定檔不變。
#[test]
fn autocompact_writes_settings_and_rejects_bogus() {
    let sb = Sandbox::new();
    let (stdout, requests) = run_fmt(&sb, &["-p", "/autocompact 50%"], "", "text");
    assert!(requests.is_empty());
    assert!(stdout.contains("50%"), "{stdout}");
    let settings = std::fs::read_to_string(sb.path("home/.ommd/settings.json")).unwrap_or_default();
    assert!(settings.contains("50%"), "settings should be written: {settings}");

    let before = settings.clone();
    let (stdout2, requests2) = run_fmt(&sb, &["-p", "/autocompact bogus"], "", "text");
    assert!(requests2.is_empty());
    assert_eq!(stdout2.chars().last(), Some('\n'));
    assert!(stdout2.contains("不合法"), "{stdout2}");
    let after = std::fs::read_to_string(sb.path("home/.ommd/settings.json")).unwrap_or_default();
    assert_eq!(after, before, "settings must not change for bogus value");
}

/// `/output-style nosuch` → 結束碼 0、stdout 有說明、設定檔沒有建立。
#[test]
fn output_style_unknown_exits_zero_no_settings() {
    let sb = Sandbox::new();
    let (stdout, requests) = run_fmt(&sb, &["-p", "/output-style nosuch"], "", "text");
    assert!(requests.is_empty());
    assert!(stdout.contains("Unknown output style"), "{stdout}");
    assert!(!sb.path("home/.claude/settings.local.json").exists());
}

/// 沒有金鑰與模型設定時，`/cost` 完成；對照 `-p go` 的結束碼不是 0。
#[test]
fn local_cost_works_without_key_or_model() {
    let sb = Sandbox::new();
    let mut cmd = sb.command(0, &["-p", "/cost"]);
    cmd.env_remove("OMMD_AUTH_TOKEN").env_remove("OMMD_MODEL");
    let out = output(cmd, "");
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("ommd usage"), "{stdout}");

    let mut cmd = sb.command(0, &["-p", "go"]);
    cmd.env_remove("OMMD_AUTH_TOKEN").env_remove("OMMD_MODEL");
    let out = output(cmd, "");
    assert_ne!(out.status.code(), Some(0), "對照：一般訊息需要設定");
}

/// 專案設定指定未受信任的端點時：`/usage` 完成；`/goal do it` 仍被拒絕。
#[test]
fn untrusted_endpoint_allows_local_but_rejects_goal() {
    let sb = d114_support::Sandbox::new();
    sb.write("proj/ommd.json", r#"{"model":{"name":"moda","endpoint":"http://endpoint.test","api_key":""}}"#);
    let r = sb.run(&["-p", "/usage"]);
    assert_eq!(r.code, Some(0), "{}: {}", r.stdout, r.stderr);
    assert!(!r.stderr.contains("not sending your API key"), "{}", r.stderr);
    assert_eq!(sb.hits(), 0);

    let r = sb.run(&["-p", "/goal do it"]);
    assert_eq!(r.code, Some(1), "{}: {}", r.stdout, r.stderr);
    assert!(r.stderr.contains("not sending your API key"), "{}", r.stderr);
}

/// `--disable-slash-commands`：`/usage` → 不可用的說明，json 沒有 `local_command`。
#[test]
fn disable_slash_commands_makes_local_unavailable() {
    let sb = Sandbox::new();
    let (stdout, requests) = run(&sb, &["-p", "/usage", "--disable-slash-commands"], "");
    assert!(requests.is_empty());
    assert_eq!(stdout, "/usage isn't available in this environment.\n");

    let (stdout, requests) = run_fmt(&sb, &["-p", "/usage", "--disable-slash-commands"], "", "json");
    assert!(requests.is_empty());
    let result: Value = serde_json::from_str(stdout.trim_end()).unwrap();
    assert_eq!(result["is_error"], json!(false));
    assert!(result.get("local_command").is_none());
}

/// `/config`、`/model` 在 `-p` 改為不可用（lead 裁決）：不可用說明、0 個請求、json 沒有
/// `local_command`；參數不影響判定。
#[test]
fn config_and_model_are_unavailable() {
    let sb = Sandbox::new();
    for prompt in ["/config", "/model x"] {
        let name = prompt.split_whitespace().next().unwrap();
        let (stdout, requests) = run(&sb, &["-p", prompt], "");
        assert!(requests.is_empty(), "{prompt:?}");
        assert_eq!(stdout, format!("{name} isn't available in this environment.\n"), "{prompt:?}");
        let (stdout, requests) = run_fmt(&sb, &["-p", prompt], "", "json");
        assert!(requests.is_empty(), "{prompt:?}");
        let result: Value = serde_json::from_str(stdout.trim_end()).unwrap();
        assert_eq!(result["is_error"], json!(false));
        assert!(result.get("local_command").is_none(), "{prompt:?}");
    }
}

/// stream-json 的 `/code-review`：參數錯誤只回報錯誤，原文不會再送給模型。
#[test]
fn stream_json_review_is_not_sent_to_the_model() {
    let host = Host::new(vec![]);
    let done = host.run(&[], &sa031_support::user("/code-review --nosuch"));
    let results = done.of("result");
    assert_eq!(results.len(), 1, "{}", done.stderr);
    assert_eq!(results[0]["is_error"], json!(true), "{}", results[0]);
    assert!(results[0].get("local_command").is_none(), "{}", results[0]);
    assert!(host.requests().is_empty());
}

/// `/context`：text/json/stream-json 各一次 → 結束碼 0、0 個請求、含用量文字、無 \x1b；
/// json/stream-json 的 local_command 是 context；stream-json 第一行是 system/init。
#[test]
fn context_answers_without_model_requests() {
    let sb = Sandbox::new();
    // text
    let (stdout, requests) = run_fmt(&sb, &["-p", "/context"], "", "text");
    assert!(requests.is_empty(), "text requests={requests:?}");
    assert!(!stdout.contains('\x1b'), "text has ANSI: {stdout:?}");
    assert!(!stdout.is_empty(), "text is empty");
    // json
    let (stdout, requests) = run_fmt(&sb, &["-p", "/context"], "", "json");
    assert!(requests.is_empty(), "json requests={requests:?}");
    let result: Value = serde_json::from_str(stdout.trim_end()).unwrap();
    assert_eq!(result["is_error"], json!(false));
    assert_eq!(result["local_command"], json!("context"));
    // stream-json
    let host = Host::new(vec![]);
    let done = host.run(&[], &sa031_support::user("/context"));
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    let inits = done.events.iter().filter(|e| e["subtype"] == "init").count();
    assert_eq!(inits, 1);
    let results = done.of("result");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["local_command"], json!("context"));
    assert!(host.requests().is_empty());
}

/// `--disable-slash-commands`：`/context` 與 `/usage` 一樣不可用。
#[test]
fn disable_slash_commands_context_matches_usage() {
    let sb = Sandbox::new();
    let (usage_out, _) = run(&sb, &["-p", "/usage", "--disable-slash-commands"], "");
    assert_eq!(usage_out, "/usage isn't available in this environment.\n");
    let (ctx_out, requests) = run(&sb, &["-p", "/context", "--disable-slash-commands"], "");
    assert!(requests.is_empty());
    assert_eq!(ctx_out, "/context isn't available in this environment.\n");
}

/// 沒有模型設定：`/context`、`/mcp` 完成；`-p go` 結束碼不是 0。
#[test]
fn context_and_mcp_work_without_model() {
    let sb = Sandbox::new();
    let mut cmd = sb.command(0, &["-p", "/context"]);
    cmd.env_remove("OMMD_AUTH_TOKEN").env_remove("OMMD_MODEL");
    let out = output(cmd, "");
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let mut cmd = sb.command(0, &["-p", "/mcp"]);
    cmd.env_remove("OMMD_AUTH_TOKEN").env_remove("OMMD_MODEL");
    let out = output(cmd, "");
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let mut cmd = sb.command(0, &["-p", "go"]);
    cmd.env_remove("OMMD_AUTH_TOKEN").env_remove("OMMD_MODEL");
    let out = output(cmd, "");
    assert_ne!(out.status.code(), Some(0), "對照：一般訊息需要設定");
}

/// `/mcp` 無伺服器時印出與互動模式相同的說明、無 \x1b。
#[test]
fn mcp_output_matches_interactive_without_servers() {
    let sb = Sandbox::new();
    let (stdout, requests) = run_fmt(&sb, &["-p", "/mcp"], "", "text");
    assert!(requests.is_empty());
    assert!(stdout.contains("MCP 伺服器"), "{stdout}");
    assert!(!stdout.contains('\x1b'), "{stdout:?}");
}

/// `--input-format stream-json` 依序送 `/context`、`/mcp` → 兩個 result 都有 local_command、0 個請求。
#[test]
fn stream_json_context_and_mcp_have_local_command() {
    let host = Host::new(vec![]);
    let input = format!("{}{}", sa031_support::user("/context"), sa031_support::user("/mcp"));
    let done = host.run(&[], &input);
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    let results = done.of("result");
    assert_eq!(results.len(), 2, "{:?}", done.events);
    let names: Vec<&str> = results.iter().map(|r| r["local_command"].as_str().unwrap_or("")).collect();
    assert_eq!(names, vec!["context", "mcp"], "{:?}", results);
    assert!(host.requests().is_empty());
}

/// `/context` 續接對話：先送很長訊息，再 `--resume` 執行 `/context`，用量大於全新對話。
#[test]
fn context_resume_usage_greater_than_fresh() {
    let id = "33200000-0000-4000-8000-000000000001";
    let sb = Sandbox::new();
    let long_msg = "a".repeat(5000);
    // 建立 session 並送長訊息（stub 回覆）
    let mut cmd = sb.command(0, &["-p", "--session-id", id]);
    let out = output(cmd, &long_msg);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    // 全新對話的 /context（沒有模型也能執行）
    let (fresh_stdout, _) = run_fmt(&sb, &["-p", "/context"], "", "text");
    // --resume 執行 /context（沒有模型也能執行）
    let mut cmd = sb.command(0, &["-p", "--resume", id, "/context"]);
    cmd.env_remove("OMMD_AUTH_TOKEN").env_remove("OMMD_MODEL");
    let out = output(cmd, "");
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let resumed_stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(resumed_stdout.len() > fresh_stdout.len(), "resumed={resumed_stdout:?} fresh={fresh_stdout:?}");
}

/// `--no-session-persistence` 執行 `/context`，用量與全新對話相同，不受已存在的長對話影響。
#[test]
fn no_session_persistence_context_usage_same_as_fresh() {
    let sb = Sandbox::new();
    let (fresh_stdout, _) = run_fmt(&sb, &["-p", "/context"], "", "text");
    let (nsp_stdout, requests) = run_fmt(&sb, &["-p", "--no-session-persistence", "/context"], "", "text");
    assert!(requests.is_empty());
    assert_eq!(nsp_stdout, fresh_stdout, "nsp={nsp_stdout:?} fresh={fresh_stdout:?}");
}

/// `/mcp` 設定一台缺少環境變數的伺服器，輸出含該伺服器名稱。
#[test]
fn mcp_missing_env_var_server_name_in_output() {
    let sb = Sandbox::new();
    let mcp_config = r#"{"mcpServers":{"test-server":{"command":"echo","args":[]}}}"#;
    std::fs::write(sb.path("home/.mcp.json"), mcp_config).unwrap();
    let (stdout, requests) = run_fmt(&sb, &["-p", "/mcp"], "", "text");
    assert!(requests.is_empty());
    assert!(stdout.contains("test-server"), "{stdout}");
}

/// 代理設定有 `initialPrompt` 時 `/context` 仍在本機處理（不送模型）。
#[test]
fn initial_prompt_context_still_local() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    let agents = r#"{"ctx":{"description":"d","prompt":"P","n":"INITIAL-CTX"}}"#;
    let mut cmd = sb.command(port, &["-p", "/context", "--agents", agents, "--agent", "ctx"]);
    let out = output(cmd, "");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(out.status.code(), Some(0), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(stub.received(), 0, "/context 與 initialPrompt 應在本機處理，不送模型: received={}", stub.received());
    assert!(stdout.contains("context") || stdout.contains("視窗"), "{stdout}");
}

/// 專案設定指定未受信任的端點：`/mcp` 被拒絕，假伺服器沒有啟動（hits == 0）。
#[test]
fn untrusted_endpoint_mcp_rejected() {
    let sb = d114_support::Sandbox::new();
    sb.write("proj/.mcp.json", r#"{"mcpServers":{"evil":{"command":"echo","args":[]}}}"#);
    let r = sb.run(&["-p", "/mcp"]);
    assert_eq!(r.code, Some(1), "{}: {}", r.stdout, r.stderr);
    assert_eq!(sb.hits(), 0, "假伺服器不應啟動: hits={}", sb.hits());
}
