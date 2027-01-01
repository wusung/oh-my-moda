//! SA-122：`PreSkillShellCommand` hook（REQ-113 FR-113-01～08）。
//! 技能內嵌命令載入前觸發；全部命令的 hook 跑完，才執行未被擋者；hook 只能擋，不能放行。
#![cfg(unix)]

use crate::d217_support::stub::{Stub, blocks};
use crate::d217_support::{BAR, Sandbox, Tui};
use serde_json::{Value, json};
use std::sync::Arc;

const BYPASS: &[&str] = &["--permission-mode", "bypassPermissions"];

fn write(sb: &Sandbox, rel: &str, text: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap()
}

/// 使用者技能 `sk`；`tools` 是 `allowed-tools`（空＝未宣告）。
fn skill(sb: &Sandbox, tools: &str, body: &str) {
    let front = if tools.is_empty() {
        String::new()
    } else {
        format!("allowed-tools: {tools}\n")
    };
    write(&sb, "home/.claude/skills/sk/SKILL.md", &format!("---\ndescription: d\n{front}---\n{body}"))
}

/// 設定 `PreSkillShellCommand` hook，matcher 為 `Bash`。
fn hook(sb: &Sandbox, hooks: &[Value]) {
    hook_matcher(sb, "Bash", hooks);
}

/// 設定 `PreSkillShellCommand` hook，指定 group matcher（用於 matcher_bash_only 測試）。
fn hook_matcher(sb: &Sandbox, matcher: &str, hooks: &[Value]) {
    sb.settings(json!({"hooks": {"PreSkillShellCommand": [{"matcher": matcher, "hooks": hooks}]}}))
}

/// 以 `cat > <絕對路徑>` 記錄 stdin（即 hook payload），結束碼 0、無輸出＝不擋。
fn record_hook(sb: &Sandbox) {
    let payload_path = sb.path("payload.json").to_string_lossy().to_string();
    hook(&sb, &[json!({"type": "command", "command": format!("cat > {payload_path}")})])
}

fn start(sb: &Sandbox, args: &[&str]) -> (Arc<Stub>, Tui) {
    let (stub, port) = Stub::start(vec![]);
    let cmd = sb.command(port, &[&["--interactive"], args].concat());
    let tui = Tui::spawn(cmd, BAR);
    tui.wait_count("❯ ", 1);
    (stub, tui)
}

/// 輸入 `input`，回傳送給模型的使用者訊息文字（技能內文，命令已換成輸出或擋下註記）。
fn sent(sb: &Sandbox, args: &[&str], input: &str) -> String {
    let (stub, mut tui) = start(sb, args);
    tui.send(&format!("{input}\r"));
    last_user(&stub.request(1))
}

/// 輸入 `input`，回傳 PTY 原始輸出（適用於 skill_content 回 Err、不送模型的情況）。
fn run_interactive_raw(sb: &Sandbox, args: &[&str], input: &str) -> String {
    let (_stub, mut tui) = start(sb, args);
    tui.send(&format!("{input}\r"));
    tui.wait_count("❯ ", 2);
    tui.raw()
}

fn last_user(request: &Value) -> String {
    let texts = blocks(request)
        .into_iter()
        .filter(|(role, b)| role == "user" && b["type"] == "text");
    texts.last().unwrap().1["text"].as_str().unwrap().to_string()
}

const BLOCKED: &str = "[not run: blocked by hook";

/// exit 2 擋下命令，不執行。
#[test]
fn exit2_blocks_the_command() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "exit 2"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.contains(BLOCKED), "{text}");
    assert!(!sb.ran("hi"), "{text}");
}

/// 空輸出（exit 0）不擋，命令照常執行。
#[test]
fn empty_output_runs_the_command() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "true"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.ends_with("X (Bash completed with no output) Y"), "{text}");
    assert!(sb.ran("hi"), "{text}");
}

/// 頂層 `decision: block` 擋下，理由代入。
#[test]
fn decision_block_blocks() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "echo '{\"decision\": \"block\", \"reason\": \"NO-BLOCK\"}'"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.contains("[not run: blocked by hook: NO-BLOCK]"), "{text}");
    assert!(!sb.ran("hi"), "{text}");
}

/// `permissionDecision: deny` 擋下。
#[test]
fn permission_deny_blocks() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "echo '{\"hookSpecificOutput\": {\"hookEventName\": \"PreSkillShellCommand\", \"permissionDecision\": \"deny\", \"permissionDecisionReason\": \"NO-DENY\"}}'"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.contains(BLOCKED), "{text}");
    assert!(!sb.ran("hi"), "{text}");
}

/// `updatedInput` 不支援，擋下。
#[test]
fn updated_input_blocks() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "echo '{\"hookSpecificOutput\": {\"hookEventName\": \"PreSkillShellCommand\", \"permissionDecision\": \"allow\", \"updatedInput\": \"echo x\"}}'"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.contains(BLOCKED), "{text}");
    assert!(!sb.ran("hi"), "{text}");
}

/// `permissionDecision: ask` 擋下（技能無法等待核准）。
#[test]
fn ask_blocks() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "echo '{\"hookSpecificOutput\": {\"hookEventName\": \"PreSkillShellCommand\", \"permissionDecision\": \"ask\"}}'"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.contains(BLOCKED), "{text}");
    assert!(!sb.ran("hi"), "{text}");
}

/// exit 1 照常執行（fail-open）。
#[test]
fn exit1_runs_the_command() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "exit 1"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.ends_with("X (Bash completed with no output) Y"), "{text}");
    assert!(sb.ran("hi"), "{text}");
}

/// 失敗＋`onFailure: "block"` 擋下。
#[test]
fn on_failure_block_blocks() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "exit 1", "onFailure": "block"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.contains(BLOCKED), "{text}");
    assert!(!sb.ran("hi"), "{text}");
}

/// 失敗無 `onFailure: "block"` 照常執行（fail-open）。
#[test]
fn failure_without_block_runs() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    hook(&sb, &[json!({"type": "command", "command": "exit 3"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.ends_with("X (Bash completed with no output) Y"), "{text}");
    assert!(sb.ran("hi"), "{text}");
}

/// 兩條命令，只擋第二條；第一條照常執行（全部 hook 跑完後才執行，互不干擾）。
#[test]
fn only_second_command_blocked() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "!`touch first` !`touch second`");
    // 計數器：第一次跑 hook（第一條命令）不擋，第二次（第二條命令）擋下。
    hook(&sb, &[json!({
        "type": "command",
        "command": "n=$(($(cat count 2>/dev/null || echo 0)+1)); echo $n > count; [ $n -eq 2 ] && exit 2"
    })]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(sb.ran("first"), "{text}");
    assert!(!sb.ran("second"), "{text}");
}

/// `disableAllHooks`（未設定 hook 事件）不觸發，命令照常執行。
#[test]
fn disable_all_hooks_runs() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "X !`touch hi` Y");
    // 不設定 PreSkillShellCommand hook。
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.ends_with("X (Bash completed with no output) Y"), "{text}");
    assert!(sb.ran("hi"), "{text}");
}

/// `continue:false` 停整個回合（不執行任何命令）。
#[test]
fn continue_false_stops_the_turn() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "!`touch hi`");
    hook(&sb, &[json!({"type": "command", "command": "echo '{\"continue\": false}'"})]);
    let text = run_interactive_raw(&sb, BYPASS, "/sk");
    assert!(text.contains("[not run: blocked by hook"), "{text}");
    assert!(!sb.ran("hi"), "{text}");
}

/// matcher 比對工具名 `Bash`；寫技能名不觸發（hook 不跑，命令執行）。
#[test]
fn matcher_bash_only() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "!`touch hi`");
    hook_matcher(&sb, "sk", &[json!({"type": "command", "command": "exit 2"})]);
    let text = sent(&sb, BYPASS, "/sk");
    assert!(text.ends_with("(Bash completed with no output)"), "{text}");
    assert!(sb.ran("hi"), "{text}");
}

/// 權限拒絕時 hook 未觸發：沒有 `allowed-tools` 且非 bypass，整個中止，hook 不跑。
#[test]
fn permission_refusal_hook_not_triggered() {
    let sb = Sandbox::new();
    record_hook(&sb);
    skill(&sb, "", "!`touch hi`");
    let text = run_interactive_raw(&sb, &[], "/sk");
    assert!(text.contains("permission check failed"), "{text}");
    assert!(!sb.path("payload.json").exists(), "hook 未觸發不應寫 payload");
}

/// `/名`（互動）的 payload：invoked_by=user、command_source=projectSettings。
#[test]
fn slash_command_payload() {
    let sb = Sandbox::new();
    record_hook(&sb);
    skill(&sb, "Bash(touch *)", "!`touch hi`");
    sent(&sb, BYPASS, "/sk");
    let payload = sb.path("payload.json");
    assert!(payload.exists(), "hook 應被觸發並寫入 payload");
    let data: Value = serde_json::from_str(&std::fs::read_to_string(payload).unwrap()).unwrap();
    assert_eq!(data["invoked_by"], "user", "{data:#}");
    assert_eq!(data["command_source"], "projectSettings", "{data:#}");
    assert_eq!(data["hook_event_name"], "PreSkillShellCommand", "{data:#}");
    assert_eq!(data["tool_name"], "Bash", "{data:#}");
    assert_eq!(data["tool_input"]["command"], "touch hi", "{data:#}");
    assert!(data["tool_use_id"].as_str().unwrap().ends_with(":inner:preamble-0"), "{data:#}");
    assert!(data.get("agent_id").is_none(), "{data:#}");
}

/// 外掛技能的 command_name 為 `外掛:技能`，command_source=plugin。
#[test]
fn plugin_skill_command_source() {
    let sb = Sandbox::new();
    record_hook(&sb);
    write(&sb, "plug/skills/sk/SKILL.md", "---\ndescription: d\n---\n!`touch hi`");
    write(&sb, "plug/.claude-plugin/plugin.json", &json!({"name": "plug"}).to_string());
    let plug = sb.path("plug");
    let args: Vec<&str> = [BYPASS, &["--plugin-dir", plug.to_str().unwrap()]].concat();
    sent(&sb, &args, "/plug:sk");
    let payload = sb.path("payload.json");
    assert!(payload.exists(), "{payload:?}");
    let data: Value = serde_json::from_str(&std::fs::read_to_string(payload).unwrap()).unwrap();
    assert_eq!(data["command_name"], "plug:sk", "{data:#}");
    assert_eq!(data["command_source"], "plugin", "{data:#}");
    assert_eq!(data["invoked_by"], "user", "{data:#}");
}
