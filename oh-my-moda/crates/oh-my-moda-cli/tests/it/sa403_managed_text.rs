//! SA-403（REQ-340 FR-340-01、02、AC-340-01、02）：managed `claudeMd` 與 `companyAnnouncements`。
//! `claudeMd` 以送給模型的請求判斷；公告以 Tui 畫面判斷。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::json;
use std::process::Stdio;

/// 執行 `ommd -p go`；回傳（最後一次模型請求 JSON，stdout，stderr）。
fn run(sb: &Sandbox, args: &[&str], envs: &[(&str, &str)]) -> (String, String, String) {
    let (stub, port) = Stub::start(vec![]);
    let mut command = sb.command(
        port,
        &[&["-p", "go", "--permission-mode", "bypassPermissions"], args].concat(),
    );
    let out = command
        .envs(envs.iter().copied())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{args:?}: {stderr}");
    assert_eq!(stub.received(), 1, "{args:?}: {stderr}");
    (stub.request(1).to_string(), stdout, stderr)
}

fn count(sent: &str, text: &str) -> usize {
    sent.matches(text).count()
}

fn write_proj(sb: &Sandbox, rel: &str, text: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// 情境 1：managed 的 `claudeMd` 含標記，另有使用者層與專案的 `AGENTS.md`。
#[test]
fn s1_managed_claude_md_comes_before_user_and_project() {
    let sb = Sandbox::new();
    std::fs::write(
        sb.path("managed.json"),
        json!({"claudeMd": "# Managed CLAUDEMD-MARK-340"}).to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
    std::fs::write(sb.path("home/.claude/AGENTS.md"), "USER-AGENTS").unwrap();
    std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
    std::fs::write(sb.path("proj/AGENTS.md"), "PROJ-AGENTS").unwrap();

    let (sent, _stdout, _stderr) = run(&sb, &[], &[]);
    assert_eq!(count(&sent, "CLAUDEMD-MARK-340"), 1, "{}", sent);
    let m = sent.find("managed claudeMd").unwrap();
    let u = sent.find("user AGENTS.md").unwrap();
    let p = sent.find("project AGENTS.md").unwrap();
    assert!(m < u && m < p, "managed claudeMd 應在使用者與專案指示檔之前");
}

/// 情境 2：同樣的鍵分別寫在使用者、專案、local 層與 `--settings` 檔，皆不生效；
/// 只有 managed 產出 1 次，stderr 不提到 claudeMd。
#[test]
fn s2_claude_md_only_from_managed() {
    let sb = Sandbox::new();
    sb.settings(json!({"claudeMd": "USER-CLAUDEMD"}));
    std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
    std::fs::write(
        sb.path("proj/.claude/settings.json"),
        json!({"claudeMd": "PROJ-CLAUDEMD"}).to_string(),
    )
    .unwrap();
    std::fs::write(
        sb.path("proj/.claude/settings.local.json"),
        json!({"claudeMd": "LOCAL-CLAUDEMD"}).to_string(),
    )
    .unwrap();
    let custom = sb.path("custom.json");
    std::fs::write(&custom, json!({"claudeMd": "CUSTOM-CLAUDEMD"}).to_string()).unwrap();
    std::fs::write(
        sb.path("managed.json"),
        json!({"claudeMd": "MANAGED-CLAUDEMD-MARK"}).to_string(),
    )
    .unwrap();

    let (sent, _stdout, stderr) = run(&sb, &["--settings", custom.to_str().unwrap()], &[]);
    assert_eq!(count(&sent, "MANAGED-CLAUDEMD-MARK"), 1, "{}", sent);
    assert_eq!(count(&sent, "USER-CLAUDEMD"), 0, "{}", sent);
    assert_eq!(count(&sent, "PROJ-CLAUDEMD"), 0, "{}", sent);
    assert_eq!(count(&sent, "LOCAL-CLAUDEMD"), 0, "{}", sent);
    assert_eq!(count(&sent, "CUSTOM-CLAUDEMD"), 0, "{}", sent);
    assert!(!stderr.contains("claudeMd"), "{stderr}");
}

/// 情境 3：值為數字、陣列、`"  "` → 0 次 `managed claudeMd` 標記區塊，啟動正常。
#[test]
fn s3_invalid_claude_md_values_are_skipped() {
    let sb = Sandbox::new();
    for content in [r#"{"claudeMd": 5}"#, r#"{"claudeMd": ["a"]}"#, r#"{"claudeMd": "   "}"#] {
        std::fs::write(sb.path("managed.json"), content).unwrap();
        let (sent, _stdout, _stderr) = run(&sb, &[], &[]);
        assert_eq!(count(&sent, "managed claudeMd"), 0, "{}: {}", content, sent);
    }
}

/// 情境 4：`claudeMdExcludes: ["**"]`，另有專案 `AGENTS.md` → `claudeMd` 仍 1 次；專案 `AGENTS.md` 0 次。
#[test]
fn s4_claude_md_excludes_do_not_apply_to_managed() {
    let sb = Sandbox::new();
    sb.settings(json!({"claudeMdExcludes": ["**"]}));
    std::fs::write(
        sb.path("managed.json"),
        json!({"claudeMd": "MANAGED-CLAUDEMD-MARK"}).to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
    std::fs::write(sb.path("proj/AGENTS.md"), "PROJ-AGENTS").unwrap();

    let (sent, _stdout, _stderr) = run(&sb, &[], &[]);
    assert_eq!(count(&sent, "MANAGED-CLAUDEMD-MARK"), 1, "{}", sent);
    assert_eq!(count(&sent, "PROJ-AGENTS"), 0, "{}", sent);
}

/// 情境 5：`--safe-mode` 0 次、`--bare` 0 次；對照 1 次；`--setting-sources user` 1 次。
#[test]
fn s5_safe_mode_bare_setting_sources() {
    let sb = Sandbox::new();
    std::fs::write(
        sb.path("managed.json"),
        json!({"claudeMd": "MANAGED-CLAUDEMD-MARK"}).to_string(),
    )
    .unwrap();

    let (sent, _stdout, _stderr) = run(&sb, &["--safe-mode"], &[]);
    assert_eq!(count(&sent, "MANAGED-CLAUDEMD-MARK"), 0, "{}", sent);
    let (sent, _stdout, _stderr) = run(&sb, &["--bare"], &[]);
    assert_eq!(count(&sent, "MANAGED-CLAUDEMD-MARK"), 0, "{}", sent);
    let (sent, _stdout, _stderr) = run(&sb, &[], &[]);
    assert_eq!(count(&sent, "MANAGED-CLAUDEMD-MARK"), 1, "{}", sent);
    let (sent, _stdout, _stderr) = run(&sb, &["--setting-sources", "user"], &[]);
    assert_eq!(count(&sent, "MANAGED-CLAUDEMD-MARK"), 1, "{}", sent);
}

/// 情境 6：`claudeMd` 含 `@extra.md`，專案有 `extra.md` → 原文送出，`extra.md` 內容 0 次。
#[test]
fn s6_at_path_is_not_expanded() {
    let sb = Sandbox::new();
    std::fs::write(
        sb.path("managed.json"),
        json!({"claudeMd": "see @extra.md"}).to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
    std::fs::write(sb.path("proj/extra.md"), "EXTRA-CONTENT").unwrap();

    let (sent, _stdout, _stderr) = run(&sb, &[], &[]);
    assert_eq!(count(&sent, "see @extra.md"), 1, "{}", sent);
    assert_eq!(count(&sent, "EXTRA-CONTENT"), 0, "{}", sent);
}

/// 情境 7：子代理的請求也含 `claudeMd`。
#[test]
fn s7_subagents_receive_managed_claude_md() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("managed.json"), json!({"claudeMd": "MANAGED-CLAUDEMD-MARK"}).to_string()).unwrap();
    let call = json!({"type": "tool_use", "id": "t1", "name": "Agent",
        "input": {"description": "d", "prompt": "SA403-PROBE", "subagent_type": "general-purpose"}});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    assert!(sb.print(port, &["-p", "go", "--permission-mode", "bypassPermissions"], &[]));
    assert_eq!(stub.received(), 3, "主會話兩次、子代理一次");
    let sent = stub.request(2).to_string();
    assert!(sent.contains("SA403-PROBE"), "第 2 個請求應是子代理：{sent}");
    assert_eq!(count(&sent, "MANAGED-CLAUDEMD-MARK"), 1, "{sent}");
}

/// 情境 8：互動模式，使用者層 `["ANN-A", "ANN-B"]`，全新的 HOME → 畫面有 `Announcement: ANN-A`，
/// 沒有 `ANN-B`；標記檔已建立。
#[test]
fn s8_interactive_first_shows_first_announcement() {
    let sb = Sandbox::new();
    sb.settings(json!({"companyAnnouncements": ["ANN-A", "ANN-B"]}));
    let (_stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.wait_count("Announcement: ANN-A", 1);
    assert_eq!(tui.count("ANN-B"), 0, "{}", tui.raw());
    assert!(sb.path("home/.config/ommd/announcements-shown").exists());
    tui.send("/exit\n");
    tui.wait_exit();
}

/// 情境 9：只有 `["ANN-B"]` 而標記檔已存在 → 顯示 `ANN-B`。
#[test]
fn s9_interactive_marker_exists_shows_next() {
    let sb = Sandbox::new();
    sb.settings(json!({"companyAnnouncements": ["ANN-B"]}));
    std::fs::create_dir_all(sb.path("home/.config/ommd")).unwrap();
    std::fs::write(sb.path("home/.config/ommd/announcements-shown"), "").unwrap();
    let (_stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.wait_count("Announcement: ANN-B", 1);
    tui.send("/exit\n");
    tui.wait_exit();
}

/// 情境 10：managed `["ANN-M"]` 加使用者層 `["ANN-U"]`，第一次啟動顯示 `ANN-M`；
/// `--safe-mode` 時只讀 managed。
#[test]
fn s10_managed_plus_user_layer() {
    let sb = Sandbox::new();
    std::fs::write(
        sb.path("managed.json"),
        json!({"companyAnnouncements": ["ANN-M"]}).to_string(),
    )
    .unwrap();
    sb.settings(json!({"companyAnnouncements": ["ANN-U"]}));

    let (_stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.wait_count("Announcement: ANN-M", 1);
    assert_eq!(tui.count("ANN-U"), 0, "{}", tui.raw());
    tui.send("/exit\n");
    tui.wait_exit();

    // --safe-mode 不讀使用者層：只有使用者層有公告時不顯示。對照：沒有旗標時顯示。
    for (args, shown) in [(&["--safe-mode"][..], 0), (&[], 1)] {
        let sb = Sandbox::new();
        sb.settings(json!({"companyAnnouncements": ["ANN-U"]}));
        let (_stub, port) = Stub::start(vec![]);
        let mut tui = Tui::start(&sb, port, BAR, args);
        assert_eq!(tui.count("Announcement: ANN-U"), shown, "{args:?}: {}", tui.raw());
        tui.send("/exit\n");
        tui.wait_exit();
    }
}

/// 情境 11：沒有設定、空陣列、非陣列 → 沒有 `Announcement:`，也沒有建立標記檔。
#[test]
fn s11_no_announcement_when_unset_or_invalid() {
    for content in ["{}", r#"{"companyAnnouncements": []}"#, r#"{"companyAnnouncements": 7}"#] {
        let sb = Sandbox::new();
        std::fs::write(sb.path("managed.json"), content).unwrap();
        let (_stub, port) = Stub::start(vec![]);
        let mut tui = Tui::start(&sb, port, BAR, &[]);
        assert_eq!(tui.count("Announcement:"), 0, "{content}: {}", tui.raw());
        assert!(!sb.path("home/.config/ommd/announcements-shown").exists(), "{content}");
        tui.send("/exit\n");
        tui.wait_exit();
    }
}

/// 情境 12：公告含 `\u001b[31m` → 畫面沒有套用該控制序列，文字仍在。
#[test]
fn s12_control_sequence_is_filtered() {
    let sb = Sandbox::new();
    sb.settings(json!({"companyAnnouncements": ["\u{001b}[31mRED"]}));
    let (_stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.wait_count("Announcement: RED", 1);
    assert_eq!(tui.count("\u{001b}[31m"), 0, "{}", tui.raw());
    tui.send("/exit\n");
    tui.wait_exit();
}

/// 情境 13：`-p`（text/json/stream-json），使用者層有公告 → stdout、stderr 都沒有公告文字，
/// 標記檔沒有建立。
#[test]
fn s13_print_mode_never_shows_announcement() {
    let sb = Sandbox::new();
    sb.settings(json!({"companyAnnouncements": ["ANN-X"]}));
    for format in ["text", "json", "stream-json"] {
        let (_sent, stdout, stderr) = run(&sb, &["--output-format", format], &[]);
        assert!(!stdout.contains("ANN-X"), "{format} stdout: {stdout}");
        assert!(!stderr.contains("ANN-X"), "{format} stderr: {stderr}");
    }
    assert!(!sb.path("home/.config/ommd/announcements-shown").exists());
}
