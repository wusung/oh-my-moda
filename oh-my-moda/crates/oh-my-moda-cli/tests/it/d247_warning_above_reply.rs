//! D-247：PostToolUse hook 警告不得疊到串流回覆上（互動模式）。
//!
//! 在 PTY 上執行真正的 ommd。子代理的 bash 觸發 PostToolUse hook，hook 輸出結構不合的
//! `updatedToolOutput`，產生「已忽略」警告。警告應經 `terminal_output::print` 收起畫面後印出，
//! 不得疊在即時回覆上。
//!
//! 改動前（直接 `eprintln!`），警告會疊在回覆文字上；改動後（`terminal_output::print`），
//! 警告分開印出，回覆、底部區與輸入草稿不受影響。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::{idle, is_divider, is_mode_row};
use crate::d217_support::stub::bash;
use crate::d217_support::{Sandbox};
use crate::d236_live_position::{gated, pieces, text, wait_text};
use serde_json::json;
use std::fs;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const MARKER: &str = "D-247-MARKER";

/// PostToolUse hook：先等檔案 `go`（ommd cwd = sandbox/proj）出現，再輸出結構不合的
/// `updatedToolOutput`（hookEventName 錯誤），產生一次「已忽略」警告。
const HOOK_CMD: &str =
    "for i in $(seq 1 200); do [ -f go ] && break; sleep 0.05; done; \
     echo '{\"hookSpecificOutput\":{\"updatedToolOutput\":{\"stdout\":\"x\",\"stderr\":\"\",\"interrupted\":false},\"hookEventName\":\"PreToolUse\"}'";

/// 主會話呼叫 Agent（背景子代理，prompt 含 marker）。
fn agent_step() -> Step {
    Step::Tool(json!({
        "type": "tool_use",
        "id": "a1",
        "name": "Agent",
        "input": {
            "run_in_background": true,
            "prompt": format!("You are a background subagent. Marker: {MARKER}. Call bash once with `echo hi`, then stall.")
        }
    }))
}

/// 在 sandbox 的 proj 目錄建立標記檔 go（ommd 的 cwd 即為 proj）。
fn touch_go(sb: &Sandbox) {
    fs::write(sb.path("proj").join("go"), "").unwrap();
}

/// 等游標停在輸入列。
fn wait_prompt(term: &crate::d214_support::Term) {
    term.wait("輸入列", |s| {
        let (lines, (row, _)) = (s.lines(), s.cursor());
        lines[row].starts_with('❯') && is_divider(&lines[row - 1])
    });
}

fn submit(term: &mut crate::d214_support::Term, message: &str) {
    wait_prompt(term);
    term.send(&format!("{message}\r"));
}

/// 互動測試：警告不得疊在串流回覆上（改動前應失敗）。
#[test]
fn warning_above_reply_in_interactive() {
    let sb = Sandbox::new();
    sb.settings(json!({
        "permissions": {"allow": ["Bash(echo hi)"]},
        "hooks": {
            "PostToolUse": [{
                "matcher": "Bash",
                "hooks": [{"command": HOOK_CMD}]
            }]
        }
    }));

    let main = vec![
        // 第 1 個主會話請求：啟動背景子代理。
        Reply::Stream(vec![agent_step()]),
        // 第 2 個主會話請求：串流 pieces(0,6) 與 pieces(6,12)。
        gated(&[pieces(0, 6), pieces(6, 12)]),
    ];
    let sub = vec![
        // 第 1 個子代理請求：bash(echo hi)，觸發 PostToolUse hook（等 go）。
        Reply::Stream(vec![Step::Tool(bash("t1", "echo hi"))]),
        // 第 2 個子代理請求：不結束，避免多觸發通知回合。
        Reply::Stream(vec![Step::Stall]),
    ];
    let (stub, port) = Stub::start_split(main, sub, MARKER);

    let mut term = crate::d214_support::Term::start(&sb, port, (120, 40), &[]);
    submit(&mut term, "go");

    // 放行並等「第05段」（pieces(0,6) 的第 5 段）。
    for _ in 0..6 {
        stub.release();
    }
    wait_text(&term, "第05段");

    // 送出草稿文字（不按 Enter）並等它出現。
    let draft = "草稿文字測試";
    term.send(draft);
    wait_text(&term, draft);

    // 建立 go，觸發子代理的 PostToolUse hook 產生警告。
    touch_go(&sb);

    // 等警告出現。
    term.wait("警告", |s| {
        s.all()
            .iter()
            .any(|l| l.contains("is ignored") && l.contains("updatedToolOutput"))
    });

    // 斷言 1：警告出現後，回覆、底部區與輸入草稿不受影響。
    assert_after_warning(&term, draft, 6, "第05段");

    // 繼續放行並等「第11段」（pieces(6,12) 的第 11 段）。
    for _ in 0..6 {
        stub.release();
    }
    wait_text(&term, "第11段");

    // 放行並完成第 1 個回合。
    stub.release();
    term.wait_done(1);

    // 斷言 2：回合完成後，警告仍只出現一次且完整，段落順序正確。
    assert_after_warning(&term, draft, 12, "第11段");
}

/// 斷言警告與畫面完整性。`n` 為目前應出現的段落總數（0-based 計數的末端，即下一個段落索引）。
fn assert_after_warning(term: &crate::d214_support::Term, draft: &str, n: usize, last_piece: &str) {
    let all = term.screen().all();
    let flat = all.join("\n");

    // 警告恰好一次且完整。
    assert_eq!(
        flat.matches("is ignored").count(),
        1,
        "警告應恰好出現一次:\\n{}",
        all.join("\n")
    );
    assert!(
        flat.contains("updatedToolOutput"),
        "警告應含 updatedToolOutput:\\n{}",
        all.join("\n")
    );

    // 第 00 到第 n-1 段各一次、順序正確。
    let positions: Vec<usize> = (0..n)
        .map(|i| {
            let needle = format!("第{i:02}段");
            assert_eq!(
                flat.matches(&needle).count(),
                1,
                "{needle} 應出現一次:\\n{}",
                all.join("\n")
            );
            flat.find(&needle).unwrap()
        })
        .collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "段落順序應正確:\\n{}", all.join("\n"));

    // 最後一段應出現。
    assert!(
        flat.contains(last_piece),
        "{last_piece} 應出現:\\n{}",
        all.join("\n")
    );

    // 分隔線 2 條、模式列 1 列、無進度列殘影。
    assert_eq!(
        term.screen().lines().iter().filter(|l| is_divider(l)).count(),
        2,
        "分隔線應為 2 條:\\n{}",
        all.join("\n")
    );
    assert_eq!(
        term.screen().lines().iter().filter(|l| is_mode_row(l)).count(),
        1,
        "模式列應為 1 列:\\n{}",
        all.join("\n")
    );
    assert!(
        !term.screen().lines().iter().any(|l| l.contains('↓')),
        "無進度列殘影:\\n{}",
        all.join("\n")
    );

    // 草稿仍在輸入列。
    assert!(flat.contains(draft), "草稿應仍在畫面:\\n{}", all.join("\n"));
    assert!(idle(&*term.screen()), "底部區應閒置:\\n{}", all.join("\n"));
}

/// `-p` 測試：警告在 stderr 恰好一次、stdout 不含（改動前後都應通過）。
#[test]
fn warning_in_p_mode_goes_to_stderr() {
    let sb = Sandbox::new();
    sb.settings(json!({
        "permissions": {"allow": ["Bash(echo hi)"]},
        "hooks": {
            "PostToolUse": [{
                "matcher": "Bash",
                "hooks": [{"command": HOOK_CMD}]
            }]
        }
    }));
    touch_go(&sb);

    let (stub, port) = Stub::start(vec![Reply::Stream(vec![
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
