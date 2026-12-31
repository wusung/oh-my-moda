//! D-247：背景子代理的 hook 警告不得疊在主會話正在顯示的回覆上。
//!
//! 在 PTY 上執行真正的 ommd。子代理的 `PostToolUse` hook 等檔案 `go` 出現後，輸出不能採用的
//! `updatedToolOutput`，ommd 因此印一次「is ignored」警告；這時主會話的回覆還在串流。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::{flat, is_divider, is_mode_row, Term};
use crate::d217_support::stub::bash;
use crate::d217_support::Sandbox;
use crate::d236_live_position::{gated, pieces, wait_text};
use serde_json::{json, Value};
use std::fs;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const MARKER: &str = "D-247-MARKER";
const DRAFT: &str = "草稿文字測試";
/// 警告的固定部分，已去掉空白（見 `flat`）。
const WARNING: &str = "updatedToolOutputisignored:hookEventNamemustbe\"PostToolUse\";themodelreceivestheoriginaltooloutputunlessanotherhookreplacesit";

/// 等 `go` 出現（最多 10 秒），再輸出事件名稱不符的 `updatedToolOutput`。
fn settings() -> Value {
    let output = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "updatedToolOutput": {"stdout": "x"}}});
    let command = format!("for i in $(seq 1 200); do [ -f go ] && break; sleep 0.05; done; echo '{output}'");
    json!({
        "permissions": {"allow": ["Bash(echo hi)"]},
        "hooks": {"PostToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]}
    })
}

fn touch_go(sb: &Sandbox) {
    fs::write(sb.path("proj").join("go"), "").unwrap();
}

/// 警告完整且只有一次、前 `n` 段各一次且順序正確、底部區只有一份、草稿還在輸入列。
fn assert_intact(term: &Term, n: usize, case: &str) {
    let screen = term.screen();
    let (lines, all) = (screen.lines(), flat(&screen.all()));
    let dump = screen.all().join("\n");
    assert_eq!(all.matches(WARNING).count(), 1, "{case}：警告\n{dump}");
    let at: Vec<usize> = (0..n)
        .map(|i| {
            let needle = format!("第{i:02}段，慢慢輸出文字。");
            assert_eq!(all.matches(&needle).count(), 1, "{case}：{needle}\n{dump}");
            all.find(&needle).unwrap()
        })
        .collect();
    assert!(at.is_sorted(), "{case}：順序\n{dump}");
    assert_eq!(lines.iter().filter(|l| is_divider(l)).count(), 2, "{case}：分隔線\n{dump}");
    assert_eq!(lines.iter().filter(|l| is_mode_row(l)).count(), 1, "{case}：模式列\n{dump}");
    let input = lines.iter().rfind(|l| l.starts_with('❯')).expect("輸入列");
    assert!(input.contains(DRAFT), "{case}：草稿\n{dump}");
}

#[test]
fn warning_does_not_overlap_the_live_reply() {
    let sb = Sandbox::new();
    sb.settings(settings());
    let agent = json!({"type": "tool_use", "id": "a1", "name": "Agent", "input": {
        "description": "check", "subagent_type": "general-purpose", "run_in_background": true,
        "prompt": format!("{MARKER}: run echo hi")
    }});
    let main = vec![Reply::Stream(vec![Step::Tool(agent)]), gated(&[pieces(0, 6), pieces(6, 12)])];
    // 子代理的第 2 個請求不結束，就不會多觸發一個通知回合。
    let sub = vec![Reply::Stream(vec![Step::Tool(bash("t1", "echo hi"))]), Reply::Stream(vec![Step::Stall])];
    let (stub, port) = Stub::start_split(main, sub, MARKER);
    let mut term = Term::start(&sb, port, (120, 40), &[]);
    term.wait("輸入列", |s| {
        let (lines, (row, _)) = (s.lines(), s.cursor());
        row > 0 && lines[row].starts_with('❯') && is_divider(&lines[row - 1])
    });
    term.send("start\r");

    stub.release(); // 只放行第 1 批；回覆維持在串流中
    wait_text(&term, "第05段");
    term.send(DRAFT);
    wait_text(&term, DRAFT);
    touch_go(&sb);
    term.wait("警告", |s| flat(&s.all()).contains("updatedToolOutputisignored"));
    stub.release();
    wait_text(&term, "第11段");
    assert_intact(&term, 12, "串流中");

    stub.release();
    term.wait_done(1);
    assert_intact(&term, 12, "完成後");
}

/// `-p`：警告只在 stderr，一次。
#[test]
fn print_mode_warns_on_stderr() {
    let sb = Sandbox::new();
    sb.settings(settings());
    touch_go(&sb);

    let (_stub, port) = Stub::start(vec![Reply::Stream(vec![
        Step::Tool(bash("t1", "echo hi")),
    ])]);

    let output = Command::new(BIN)
        .current_dir(sb.path("proj"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", sb.path("home"))
        .env("OMMD_SESSIONS_DIR", sb.path("sessions"))
        .env("OMMD_MEMORY_DIR", sb.path("memory"))
        .env("OMMD_INTERRUPT_DIR", sb.path("interrupts"))
        .env("OMMD_TMPDIR", sb.path("tmp"))
        .env("OMMD_MANAGED_SETTINGS_FILE", sb.path("managed.json"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "stub")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("NO_PROXY", "127.0.0.1")
        .env("TERM", "xterm-256color")
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args(["-p", "run bash"])
        .output()
        .expect("spawn ommd -p");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(output.status.success(), "ommd -p 應成功，stderr: {stderr}");

    // 警告在 stderr 恰好一次。
    let stderr_count = stderr.matches("is ignored").count();
    assert_eq!(
        stderr_count,
        1,
        "警告應在 stderr 恰好出現一次，stderr: {stderr}"
    );
    assert!(
        stderr.contains("updatedToolOutput"),
        "stderr 應含 updatedToolOutput，stderr: {stderr}"
    );

    // stdout 不含警告。
    assert!(
        !stdout.contains("is ignored"),
        "stdout 不得含警告，stdout: {stdout}"
    );
    assert!(
        !stdout.contains("updatedToolOutput"),
        "stdout 不得含 updatedToolOutput，stdout: {stdout}"
    );
}
