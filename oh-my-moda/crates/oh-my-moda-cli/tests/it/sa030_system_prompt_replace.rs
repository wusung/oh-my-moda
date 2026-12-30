//! SA-030（REQ-030）第 2 部分：`--system-prompt[-file]` 取代系統提示，CLAUDE.md 與動態段落
//! 改放第一則使用者訊息（FR-030-07）。

use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::{json, Value};
use std::process::{Output, Stdio};

const SYS: &str = "REPLACE-MARK";
const FILE_SYS: &str = "FILE-SYS-MARK\n";
const APPEND: &str = "APPEND-MARK";

fn sandbox() -> Sandbox {
    Sandbox::new()
}

fn run(sb: &Sandbox, port: u16, args: &[&str]) -> Output {
    sb.command(port, &[&["-p", "go"], args].concat()).stdin(Stdio::null()).output().unwrap()
}

/// 以 `-p go` 執行一次，回傳 stub 收到的第一個請求 JSON。
#[track_caller]
fn sent(args: &[&str]) -> Value {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, args);
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    stub.request(1)
}

/// 請求的 system 欄位；不存在時回 None。
fn system_of(request: &Value) -> Option<String> {
    match &request["system"] {
        Value::String(text) => Some(text.clone()),
        _ => None,
    }
}

/// 訊息陣列中所有使用者訊息的內文字串（連接）。
fn user_contents(request: &Value) -> String {
    request["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["role"] == "user")
        .filter_map(|m| m["content"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

// ── FR-030-01：取代系統提示 ──────────────────────────────────────────

/// 測試表 1：`--system-prompt R`，system 恰好等於 R。
#[test]
fn system_prompt_replaces_entire_system() {
    let request = sent(&["--system-prompt", SYS]);
    assert_eq!(system_of(&request), Some(SYS.to_string()));
    // 不再有內建的工具與安全指引。
    assert!(!user_contents(&request).is_empty());
}

// 測試表 1（檔案）：`--system-prompt-file`，檔案保留檔尾換行。
#[test]
fn system_prompt_file_keeps_trailing_newline() {
    let sb = sandbox();
    std::fs::write(sb.path("proj/sys.txt"), FILE_SYS).unwrap();
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &["--system-prompt-file", "sys.txt"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let request = stub.request(1);
    assert_eq!(system_of(&request), Some(FILE_SYS.to_string()));
}

// 測試表 2：兩者併用，兩種順序，皆為 `FILE-SYS-MARK\n\nX`。
#[test]
fn system_prompt_file_and_text_in_either_order() {
    let sb = sandbox();
    std::fs::write(sb.path("proj/sys.txt"), FILE_SYS).unwrap();
    for args in [
        ["--system-prompt-file", "sys.txt", "--system-prompt", "X"],
        ["--system-prompt", "X", "--system-prompt-file", "sys.txt"],
    ] {
        let (stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, &args);
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        let request = stub.request(1);
        assert_eq!(
            system_of(&request),
            Some(format!("{FILE_SYS}\n\nX")),
            "{args:?}"
        );
    }
}

// 測試表 3：`R` 加附加文字 → `R\n\nA`；重複 `--system-prompt` 只有最後一個。
#[test]
fn system_prompt_with_append_and_repeat() {
    let request = sent(&["--system-prompt", SYS, "--append-system-prompt", APPEND]);
    assert_eq!(system_of(&request), Some(format!("{SYS}\n\n{APPEND}")));

    let request = sent(&["--system-prompt", "FIRST", "--system-prompt", SYS]);
    assert_eq!(system_of(&request), Some(SYS.to_string()));
}

// ── FR-030-01：空白取代成空 ──────────────────────────────────────────

/// 測試表 4：空字串、全空白、空檔案 → 請求沒有 system，仍有提醒。
#[test]
fn empty_replace_yields_no_system() {
    // 空字串。
    let request = sent(&["--system-prompt", ""]);
    assert!(system_of(&request).is_none());
    // 全空白。
    let request = sent(&["--system-prompt", "   "]);
    assert!(system_of(&request).is_none());
    // 空檔案。
    let sb = sandbox();
    std::fs::write(sb.path("proj/empty.txt"), "").unwrap();
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &["--system-prompt-file", "empty.txt"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let request = stub.request(1);
    assert!(system_of(&request).is_none());
    // 對照：不加旗標時有 `You are ommd` 在 system。
    let request = sent(&[]);
    assert!(system_of(&request).unwrap().contains("You are ommd"));
}

// ── FR-030-01：錯誤處理 ──────────────────────────────────────────────

/// 測試表 5：檔案不存在；是目錄 → 結束碼 1、訊息正確、0 個請求、沒有會話檔。
#[test]
fn missing_file_or_directory_stops_before_any_request() {
    for path in ["gone.txt", "."] {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, &["--system-prompt-file", path]);
        assert_eq!(out.status.code(), Some(1), "{path}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(stderr.trim_end(), format!("Error: System prompt file not found: {path}"));
        assert_eq!(stub.received(), 0, "{path}");
        assert!(!sb.path("sessions").exists(), "{path}");
        // 對照：同一個環境指定存在的檔案時會送出請求並建立會話。
        std::fs::write(sb.path("proj/sys.txt"), SYS).unwrap();
        assert!(run(&sb, port, &["--system-prompt-file", "sys.txt"]).status.success(), "{path}");
        assert!(stub.received() > 0 && sb.path("sessions").exists(), "{path}");
    }
}

// ── FR-030-07：提醒放第一則使用者訊息 ────────────────────────────────

#[cfg(unix)]
mod unix_only {
    use super::*;
    use crate::sa351_support::{server, Sandbox as McpSandbox};

    /// CLAUDE.md + 帶 instructions 的 MCP + git repo。
    /// 第一則 user 訊息的第一個區塊是提醒，含 CLAUDE.md、工作目錄、MCP 說明；
    /// 之後才是 `go`；整個請求沒有 `- git:`。
    #[test]
    fn claude_md_and_mcp_go_to_reminder() {
        let sb = McpSandbox::new(&[("srv", server("Use the mcp tool."))], &[]);
        std::fs::write(sb.path("proj/CLAUDE.md"), "PROJECT-RULES\n").unwrap();
        // git repo：建立 .git，確保 git 資訊不會送出（取代模式不查 git）。
        std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
        let stderr = sb.print_plain(&["-p", "go", "--system-prompt", SYS]);
        let _ = stderr;
        let requests = sb.requests();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        // 沒有 system 訊息。
        assert!(system_of(request).is_none(), "system={:?}", system_of(request));
        // 第一則 user 訊息的第一個區塊是提醒。
        let first_user = request["messages"][0]["content"].as_str().unwrap();
        assert!(first_user.starts_with("<system-reminder>"), "{first_user}");
        assert!(first_user.contains("PROJECT-RULES"), "{first_user}");
        assert!(first_user.contains("Use the mcp tool."), "{first_user}");
        // CWD（工作目錄）在環境區塊中。
        assert!(first_user.contains("CWD:"), "{first_user}");
        // 之後才是使用者輸入 `go`。
        assert!(first_user.contains("go"), "{first_user}");
        // 整個請求沒有 `- git:`。
        let all = serde_json::to_string(request).unwrap();
        assert!(!all.contains("- git:"), "{all}");
    }

    /// 對照（測試表 7）：不加旗標；只有附加旗標 → CLAUDE.md 在 system，不在 messages；
    /// 環境資訊有 `- git:`。
    #[test]
    fn no_replace_claude_md_stays_in_system() {
        let sb = McpSandbox::new(&[], &[]);
        std::fs::write(sb.path("proj/CLAUDE.md"), "PROJECT-RULES\n").unwrap();
        std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
        // 不加旗標。
        sb.print_plain(&["-p", "go"]);
        let system = sb.system();
        assert!(system.contains("PROJECT-RULES"), "system:\n{system}");
        // 只有附加旗標。
        sb.write("mcp.json", &json!({}));
        sb.print_plain(&["-p", "go", "--append-system-prompt", "APPENDED"]);
        let system = sb.system();
        assert!(system.contains("PROJECT-RULES"), "system:\n{system}");
        assert!(system.contains("APPENDED"), "system:\n{system}");
        // 環境資訊有 `- git:`。
        assert!(system.contains("- git:"), "system:\n{system}");
    }

    /// 測試表 14：`--bare --system-prompt R` → system 恰好 `R`，沒有提醒；
    /// 對照：只有 `--bare` 時有 `CWD:`。
    #[test]
    fn bare_replace_has_no_reminder() {
        let request = sent(&["--bare", "--system-prompt", SYS]);
        assert_eq!(system_of(&request), Some(SYS.to_string()));
        let messages = request["messages"].as_array().unwrap();
        // 沒有提醒 user 訊息。
        assert_eq!(messages.len(), 1, "messages: {:?}", messages);
        assert_eq!(messages[0]["content"], "go");
        // 對照：只有 `--bare` 時有 `CWD:`。
        let request = sent(&["--bare"]);
        assert!(system_of(&request).unwrap().contains("CWD:"));
    }

}

// ── 非 unix 的對照測試 ───────────────────────────────────────────────

/// 測試表 12 對照（非 unix）：不加 `--system-prompt` 時，system 含預設內容（不含 REPLACE-MARK）。
#[test]
fn no_replace_system_has_default_content() {
    let request = sent(&[]);
    let system = system_of(&request).unwrap();
    assert!(system.contains("You are ommd"));
    assert!(!system.contains("REPLACE-MARK"));
}

// ── 互動模式 ─────────────────────────────────────────────────────────

/// 測試表 15：互動模式 `R` 加附加文字 → `R\n\nA`。
#[cfg(unix)]
#[test]
fn interactive_replace_with_append() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &["--system-prompt", SYS, "--append-system-prompt", APPEND]);
    tui.send("go\r");
    let request = stub.request(1);
    assert_eq!(system_of(&request), Some(format!("{SYS}\n\n{APPEND}")));
}

// ── --help ───────────────────────────────────────────────────────────

/// 測試表 16：`--help` 有 `--system-prompt`，清單中沒有 `--system-prompt-file`。
#[test]
fn help_lists_system_prompt_but_not_file_flag() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ommd"))
        .arg("--help")
        .output()
        .expect("執行 ommd --help 失敗");
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("--system-prompt"), "help:\n{help}");
    assert!(!help.contains("--system-prompt-file"), "help:\n{help}");
}
