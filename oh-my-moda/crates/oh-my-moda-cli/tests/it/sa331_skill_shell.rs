//! SA-331 第 2 批（REQ-302 FR-302-01～07、12）：技能與自訂命令的內嵌命令。
//! 在 PTY 上輸入 `/<名稱>`，或由模型以 `Skill` 工具呼叫；以送給模型的請求與實際產生的檔案判斷。
#![cfg(unix)]

use crate::d217_support::stub::{Reply, Stub, blocks};
use crate::d217_support::{BAR, ESC, Sandbox, Tui};
use serde_json::{Value, json};
use std::sync::Arc;

const BYPASS: &[&str] = &["--permission-mode", "bypassPermissions"];
const REFUSED: &str = "Shell command permission check failed for pattern ";
const FAILED: &str = "Shell command failed for pattern ";
const DISABLED: &str = "[shell command execution disabled by policy]";
/// 記下自己的 PID 後一直執行。
const FOREVER: &str = "echo $$ > pid; exec sleep 300";

fn write(sb: &Sandbox, rel: &str, text: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// 使用者技能 `sk`；`tools` 是 `allowed-tools`，可為空。
fn skill(sb: &Sandbox, tools: &str, body: &str) {
    let front = if tools.is_empty() { String::new() } else { format!("allowed-tools: {tools}\n") };
    write(sb, "home/.claude/skills/sk/SKILL.md", &format!("---\ndescription: d\n{front}---\n{body}"));
}

fn start(sb: &Sandbox, args: &[&str], envs: &[(&str, &str)]) -> (Arc<Stub>, Tui) {
    let (stub, port) = Stub::start(vec![]);
    let mut cmd = sb.command(port, &[&["--interactive"], args].concat());
    cmd.envs(envs.iter().copied());
    let tui = Tui::spawn(cmd, BAR);
    tui.wait_count("❯ ", 1);
    (stub, tui)
}

/// 請求中最後一則使用者訊息的文字。
fn last_user(request: &Value) -> String {
    let texts = blocks(request).into_iter().filter(|(role, b)| role == "user" && b["type"] == "text");
    texts.last().unwrap().1["text"].as_str().unwrap().to_string()
}

/// 輸入 `input`，回傳送給模型的內容。
fn sent(sb: &Sandbox, args: &[&str], input: &str) -> String {
    let (stub, mut tui) = start(sb, args, &[]);
    tui.send(&format!("{input}\r"));
    last_user(&stub.request(1))
}

/// 輸入 `/sk…` 後中止並顯示 `message`；沒有送請求，而且接著輸入的訊息照常送出。
fn stopped(sb: &Sandbox, args: &[&str], input: &str, message: &str) {
    let (stub, mut tui) = start(sb, args, &[]);
    tui.send(&format!("{input}\r"));
    tui.wait_count(message, 1);
    tui.send("NEXT-MESSAGE\r");
    let request = stub.request(1);
    assert_eq!(last_user(&request), "NEXT-MESSAGE");
    assert!(!request.to_string().contains("Base directory for this skill"), "中止的技能不送出：{request:#}");
}

fn gone(sb: &Sandbox, tui: &Tui) {
    let pid = std::fs::read_to_string(sb.path("proj/pid")).unwrap();
    let stat = format!("/proc/{}/stat", pid.trim());
    // 已結束但還沒被回收的行程（狀態 Z）也算結束。
    tui.wait("命令的行程結束", || std::fs::read_to_string(&stat).map_or(true, |s| s.contains(") Z ")));
}

/// AC-302-01（S1～S5）、S6、S10、S14：輸出代入內文；`K=!` 不是命令。
#[test]
fn sa331_outputs_replace_the_commands() {
    let sb = Sandbox::new();
    write(&sb, "proj/a.txt", "x\n");
    let body = "X !`echo hi` Y\nK=!`echo no`\n```!\necho one\necho two\n```\nE !`echo err >&2` E\nN !`true` N\nG !`grep zzz a.txt` G\nA !`echo $ARGUMENTS` A";
    skill(&sb, "Bash(echo *), Bash(true)", body);
    let none = "(Bash completed with no output)";
    let want = format!("X hi Y\nK=!`echo no`\none\ntwo\nE err E\nN {none} N\nG {none} G\nA v w A");
    let text = sent(&sb, &[], "/sk v w");
    assert!(text.ends_with(&format!("\n\n{want}")), "{text}");
}

/// AC-302-02、03、04、09：需要核准、被 deny、其中一個沒放行、參數改變命令，都整個中止。
#[test]
fn sa331_commands_that_are_not_allowed_stop_the_skill() {
    let sb = Sandbox::new();
    skill(&sb, "", "!`touch zz`");
    stopped(&sb, &[], "/sk", &format!("{REFUSED}\"!`touch zz`\": "));
    assert!(!sb.ran("zz"));

    skill(&sb, "Bash(touch first)", "!`touch first` !`touch second`");
    stopped(&sb, &[], "/sk", &format!("{REFUSED}\"!`touch second`\": "));
    assert!(!sb.ran("first") && !sb.ran("second"), "全部放行後才執行");

    skill(&sb, "Bash(echo *)", "!`echo $ARGUMENTS`");
    stopped(&sb, &[], "/sk a;touch p3", &format!("{REFUSED}\"!`echo a;touch p3`\": "));
    assert!(!sb.ran("p3"));

    sb.settings(json!({"permissions": {"deny": ["Bash(echo *)"]}}));
    stopped(&sb, &[], "/sk a", &format!("{REFUSED}\"!`echo a`\": "));
}

/// 上一個測試的對照組：`allowed-tools` 允許時執行並送出。
#[test]
fn sa331_allowed_tools_let_the_command_run() {
    let sb = Sandbox::new();
    skill(&sb, "Bash(touch *)", "D !`touch zz` D");
    let text = sent(&sb, &[], "/sk");
    assert!(sb.ran("zz") && text.ends_with("D (Bash completed with no output) D"), "{text}");
}

/// AC-302-05：命令失敗時中止並顯示輸出。
#[test]
fn sa331_a_failing_command_stops_the_skill() {
    let sb = Sandbox::new();
    skill(&sb, "", "!`echo bad; exit 3`");
    stopped(&sb, BYPASS, "/sk", &format!("{FAILED}\"!`echo bad; exit 3`\": [stderr]"));
}

/// AC-302-08：輸出與參數值中的標記只是文字。
#[test]
fn sa331_output_and_arguments_are_not_scanned() {
    let sb = Sandbox::new();
    write(&sb, "proj/out.txt", "!`touch p1`\n");
    skill(&sb, "", "O !`cat out.txt` P $ARGUMENTS");
    let text = sent(&sb, BYPASS, "/sk !`touch p2`");
    assert!(text.ends_with("O !`touch p1` P !`touch p2`"), "{text}");
    assert!(!sb.ran("p1") && !sb.ran("p2"));
}

/// AC-302-06、12：停用時換成固定文字、命令沒有執行；local 層可以取消專案層的設定。自訂命令與外掛技能相同。
#[test]
fn sa331_disable_skill_shell_execution() {
    let sb = Sandbox::new();
    let body = "D !`touch \"$0\"` D";
    skill(&sb, "", body);
    write(&sb, "proj/.claude/commands/cmd.md", body);
    write(&sb, "plug/skills/sk/SKILL.md", &format!("---\ndescription: d\n---\n{body}"));
    write(&sb, "plug/.claude-plugin/plugin.json", &json!({"name": "plug"}).to_string());
    let plug = sb.path("plug");
    let args = [BYPASS, &["--plugin-dir", plug.to_str().unwrap()]].concat();
    let inputs = [("/sk", "f1"), ("/cmd", "f2"), ("/plug:sk", "f3")];

    write(&sb, "proj/.claude/settings.json", &json!({"disableSkillShellExecution": true}).to_string());
    for (name, file) in inputs {
        let text = sent(&sb, &args, &format!("{name} {file}"));
        assert!(text.ends_with(&format!("D {DISABLED} D")), "{name}：{text}");
        assert!(!sb.ran(file), "{name}");
    }
    write(&sb, "proj/.claude/settings.local.json", &json!({"disableSkillShellExecution": false}).to_string());
    for (name, file) in inputs {
        let text = sent(&sb, &args, &format!("{name} {file}"));
        assert!(text.ends_with("D (Bash completed with no output) D") && sb.ran(file), "{name}：{text}");
    }
}

/// AC-302-11：逾時就中止，不移入背景，沒有殘留的行程。
#[test]
fn sa331_a_timeout_stops_the_command() {
    let sb = Sandbox::new();
    skill(&sb, "", &format!("!`{FOREVER}`"));
    let (stub, mut tui) = start(&sb, BYPASS, &[("OMMD_BASH_TIMEOUT_SECS", "2")]);
    tui.send("/sk\r");
    tui.wait_count(FAILED, 1);
    gone(&sb, &tui);
    assert_eq!(stub.received(), 0);
}

/// NFR-302-01：Esc 中止並停止命令，不送請求；之後的訊息照常送出。
#[test]
fn sa331_esc_stops_the_command() {
    let sb = Sandbox::new();
    skill(&sb, "", &format!("!`{FOREVER}`"));
    let (stub, mut tui) = start(&sb, BYPASS, &[]);
    tui.send("/sk\r");
    let pid = sb.path("proj/pid");
    tui.wait("命令開始", || std::fs::read_to_string(&pid).is_ok_and(|s| s.ends_with('\n')));
    tui.send(ESC);
    tui.wait_interrupted(1);
    gone(&sb, &tui);
    assert_eq!(stub.received(), 0);
    tui.send("NEXT-MESSAGE\r");
    assert_eq!(last_user(&stub.request(1)), "NEXT-MESSAGE");
}

/// AC-302-07：模型以 `Skill` 呼叫，命令沒放行時工具結果是錯誤，會話繼續；放行時內文含輸出。
#[test]
fn sa331_the_skill_tool_reports_the_refusal() {
    let run = |body: &str| {
        let sb = Sandbox::new();
        skill(&sb, "", body);
        let call = json!({"type": "tool_use", "id": "t1", "name": "Skill", "input": {"skill": "sk"}});
        let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
        assert!(sb.print(port, &["-p", "go"], &[]), "會話正常結束");
        assert!(!sb.ran("zz"));
        let request = stub.request(2);
        let (_, result) = blocks(&request).into_iter().find(|(_, b)| b["tool_use_id"] == "t1").unwrap();
        (result, last_user(&request))
    };
    let (result, _) = run("!`touch zz`");
    assert_eq!(result["is_error"], true, "{result:#}");
    assert!(result["content"].to_string().contains("permission check failed for pattern"), "{result:#}");

    let (result, text) = run("X !`echo hi` Y");
    assert_ne!(result["is_error"], true, "{result:#}");
    assert!(text.ends_with("X hi Y"), "{text}");
}
