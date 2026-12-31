//! `UserPromptSubmit` hook 測試的共用部分（SA-346 第 2 批）：設定 hook、以 `-p` 執行、讀 hook 的輸入與次數。

use crate::d217_support::stub::blocks;
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::process::Stdio;

pub const PROMPT: &str = "SA346-ORIGINAL-TEXT";
/// hook 內容送給模型時的開頭。
pub const PREFIX: &str = "UserPromptSubmit hook ";

/// 一個 command hook：記一次執行、保存輸入、印出 `stdout`，以 `code` 結束。`name` 區分同一沙盒的多個 hook。
pub fn hook(sb: &Sandbox, name: &str, stdout: &str, code: i32) -> Value {
    std::fs::write(sb.path("").join(format!("out-{name}")), stdout).unwrap();
    let (root, stderr) = (sb.path(""), if code == 0 { "" } else { "echo WHY-STDERR >&2; " });
    let root = root.display();
    json!({"type": "command", "command": format!("cat >> '{root}/inputs'; echo >> '{root}/inputs'; cat '{root}/out-{name}'; {stderr}exit {code}")})
}

/// 安裝 `SessionStart` hook（matcher 為 source；`None`＝`*` 全部來源）。
pub fn install_session_start(sb: &Sandbox, hooks: &[Value], matcher: Option<&str>) {
    let group = match matcher {
        Some(m) => json!({"matcher": m, "hooks": hooks}),
        None => json!({"hooks": hooks}),
    };
    sb.settings(json!({"hooks": {"SessionStart": [group]}}));
}

/// `SessionStart` command hook：記一次執行、保存輸入、印出 `stdout`，以 `code` 結束。
pub fn session_start_hook(sb: &Sandbox, stdout: &str, code: i32) -> Value {
    std::fs::write(sb.path("").join("out-session-start"), stdout).unwrap();
    let (root, stderr) = (sb.path(""), if code == 0 { "" } else { "echo WHY-STDERR >&2; " });
    let root = root.display();
    json!({"type": "command", "command": format!("cat >> '{root}/inputs'; echo >> '{root}/inputs'; cat '{root}/out-session-start'; {stderr}exit {code}")})
}

/// `hookSpecificOutput.additionalContext` 給 `SessionStart`。
pub fn session_start_context(text: &str) -> String {
    json!({"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": text}}).to_string()
}

/// `systemMessage` 給 `SessionStart`。
pub fn session_start_system_message(text: &str) -> String {
    json!({"systemMessage": text}).to_string()
}

/// `SessionStart` hook 輸入欄位斷言用的 helper：讀取所有 hook 輸入。
pub fn session_start_inputs(sb: &Sandbox) -> Vec<Value> {
    inputs(sb)
}

/// 只在輸入含 `BLOCK-ME` 時輸出 `stdout`，其他訊息輸出 `{}`。
pub fn hook_on_marker(sb: &Sandbox, stdout: &str) -> Value {
    std::fs::write(sb.path("").join("out-marker"), stdout).unwrap();
    let root = sb.path("");
    let root = root.display();
    json!({"type": "command", "command": format!("input=$(cat); echo \"$input\" >> '{root}/inputs'; case \"$input\" in *BLOCK-ME*) cat '{root}/out-marker';; *) echo '{{}}';; esac")})
}

pub fn install(sb: &Sandbox, hooks: &[Value]) {
    sb.settings(json!({"hooks": {"UserPromptSubmit": [{"hooks": hooks}]}}));
}

pub fn block(reason: &str) -> String {
    json!({"decision": "block", "reason": reason}).to_string()
}

pub fn context(text: &str) -> String {
    json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": text}}).to_string()
}

/// hook 每次執行收到的輸入。
pub fn inputs(sb: &Sandbox) -> Vec<Value> {
    let text = std::fs::read_to_string(sb.path("").join("inputs")).unwrap_or_default();
    text.lines().filter(|l| !l.is_empty()).map(|l| serde_json::from_str(l).unwrap()).collect()
}

pub struct Out {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Out {
    /// stdout 每一行的 JSON。
    #[track_caller]
    pub fn events(&self) -> Vec<Value> {
        self.stdout.lines().map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}：{l}\n{}", self.stderr))).collect()
    }
}

pub fn run(sb: &Sandbox, port: u16, args: &[&str]) -> Out {
    let mut cmd = sb.command(port, args);
    cmd.env("CLAUDE_CODE_MAX_RETRIES", "1").stdin(Stdio::null());
    let out = assert_cmd::Command::from_std(cmd).timeout(std::time::Duration::from_secs(60)).output().unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    Out { code: out.status.code(), stdout: text(&out.stdout), stderr: text(&out.stderr) }
}

/// 請求中 user 的文字區塊，依序。
pub fn user_texts(body: &Value) -> Vec<String> {
    let texts = blocks(body).into_iter().filter(|(role, b)| role == "user" && b["type"] == "text");
    texts.map(|(_, b)| b["text"].as_str().unwrap().to_string()).collect()
}

/// 請求中的 hook 內容，依序。
pub fn hook_texts(body: &Value) -> Vec<String> {
    user_texts(body).into_iter().filter(|t| t.contains(PREFIX)).collect()
}

/// `informational` 事件的（level, content）。
pub fn informational(events: &[Value]) -> Vec<(String, String)> {
    let text = |v: &Value| v.as_str().unwrap().to_string();
    events.iter().filter(|e| e["subtype"] == "informational").map(|e| (text(&e["level"]), text(&e["content"]))).collect()
}
