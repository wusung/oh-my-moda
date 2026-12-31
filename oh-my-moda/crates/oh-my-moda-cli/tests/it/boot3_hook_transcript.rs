//! BOOT-3：`PreToolUse` 與 `Stop` 的輸入皆含 `transcript_path`，且兩者是
//! 同一個絕對路徑；`Stop` 執行時會話檔已含本回合的使用者訊息與工具呼叫。
//! `--no-session-persistence` 時輸入不含 `transcript_path`，但兩個 hook 仍執行。
//!
//! 用 `d217_support` 的 `Sandbox` 與 `Stub`；模型先呼叫 `bash ("echo boot3-tool-ran")`，
//! 再回答文字。hook 用 `jq` 從輸入取 `transcript_path`，把輸入與當下的會話檔
//! 各複製到沙盒內的檔案。

use crate::d217_support::Sandbox;
use crate::d217_support::stub::{bash, text, Reply, Stub};
use serde_json::{json, Value};
use std::process::{Command, Stdio};

/// Hook 腳本：讀 stdin 的 hook 輸入，用 jq 取 `transcript_path`，把輸入與會話檔
/// 各複製到 `$HOME` 下的檔案，供測試斷言。兩個事件共用同一支腳本，
/// 依 `hook_event_name` 分檔。
const HOOK: &str = r#"
in=$(cat)
event=$(printf '%s' "$in" | jq -r '.hook_event_name // empty')
tp=$(printf '%s' "$in" | jq -r '.transcript_path // empty')
printf '%s' "$in" > "$HOME/ommd-boot3-$event-input.json"
if [ -n "$tp" ] && [ -f "$tp" ]; then
    cp "$tp" "$HOME/ommd-boot3-$event-transcript.txt"
fi
exit 0
"#;

fn require_jq() {
    assert!(
        Command::new("jq").arg("--version").output().map(|o| o.status.success()).unwrap_or(false),
        "boot3 hook test needs jq on PATH"
    );
}

/// 寫 hooks 設定：PreToolUse（matcher `*`）與 Stop 各掛一支命令 hook。
fn settings(sb: &Sandbox) {
    sb.settings(json!({
        "hooks": {
            "PreToolUse": [
                {"matcher": "*", "hooks": [{"type": "command", "command": HOOK}]}
            ],
            "Stop": [
                {"hooks": [{"type": "command", "command": HOOK}]}
            ]
        }
    }));
}

/// 執行 `ommd -p`：模型先呼叫 bash，再回答文字；回傳子行程輸出。
fn run_print(sb: &Sandbox, extra_args: &[&str]) -> std::process::Output {
    let (stub, port) = Stub::start(vec![
        Reply::Json(vec![text("boot3-run-this"), bash("tb1", "echo boot3-tool-ran")]),
        Reply::Json(vec![text("ok")]),
    ]);
    let _ = stub;
    settings(sb);
    let mut cmd = sb.command(port, &["-p", "--permission-mode", "bypassPermissions"]);
    cmd.args(extra_args)
        .arg("--print")
        .arg("boot3-run-this")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd.output().expect("spawn ommd")
}

/// 讀 hook 腳本存下的某個事件輸入。
fn input_of(home: &std::path::Path, event: &str) -> Value {
    let path = home.join(format!("ommd-boot3-{event}-input.json"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!("找不到 {event} 輸入檔 {path:?}: {e}")
    }))
    .unwrap()
}

#[test]
fn stop_and_pre_tool_hooks_get_the_transcript() {
    require_jq();
    let sb = Sandbox::new();
    let out = run_print(&sb, &[]);
    assert!(
        out.status.success(),
        "ommd -p 必須成功；stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let home = sb.path("home");
    let pre = input_of(&home, "PreToolUse");
    let pre_tp = pre["transcript_path"]
        .as_str()
        .expect("PreToolUse 輸入應有 transcript_path");
    assert!(!pre_tp.is_empty(), "transcript_path 不得為空");
    assert!(
        std::path::Path::new(pre_tp).is_absolute(),
        "transcript_path 應為絕對路徑：{pre_tp}"
    );

    let stop = input_of(&home, "Stop");
    let stop_tp = stop["transcript_path"]
        .as_str()
        .expect("Stop 輸入應有 transcript_path");
    assert_eq!(stop_tp, pre_tp, "PreToolUse 與 Stop 的 transcript_path 應相同");

    let transcript = std::fs::read_to_string(home.join("ommd-boot3-Stop-transcript.txt")).unwrap_or_else(|e| {
        panic!("找不到 Stop 會話檔副本: {e}")
    });
    assert!(
        transcript.contains("boot3-run-this"),
        "會話檔應含使用者的提問：{transcript}"
    );
    assert!(
        transcript.contains("echo boot3-tool-ran"),
        "會話檔應含這次工具呼叫：{transcript}"
    );
}

#[test]
fn no_transcript_without_session_persistence() {
    require_jq();
    let sb = Sandbox::new();
    let out = run_print(&sb, &["--no-session-persistence"]);
    assert!(
        out.status.success(),
        "ommd -p --no-session-persistence 必須成功；stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let home = sb.path("home");
    let pre = input_of(&home, "PreToolUse");
    assert!(
        pre.get("transcript_path").is_none(),
        "無會話持久化時 PreToolUse 不應有 transcript_path：{pre}"
    );
    assert!(
        pre["session_id"].as_str().is_some_and(|s| !s.is_empty()),
        "PreToolUse 應仍有 session_id：{pre}"
    );

    let stop = input_of(&home, "Stop");
    assert!(
        stop.get("transcript_path").is_none(),
        "無會話持久化時 Stop 不應有 transcript_path：{stop}"
    );
    assert!(
        stop["session_id"].as_str().is_some_and(|s| !s.is_empty()),
        "Stop 應仍有 session_id：{stop}"
    );
}
