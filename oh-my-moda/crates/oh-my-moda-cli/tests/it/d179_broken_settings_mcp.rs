//! D-179（REQ-115 FR-115-13、AC-115-12～17）：設定檔損毀時不啟動任何 MCP 伺服器。
#![cfg(target_os = "linux")]

#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Run, Sandbox, Ui, DENY_BAD};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::process::Output;

/// `DENY_BAD` 缺右括號。
const TRUNCATED: &str = r#"{"deniedMcpServers":[{"serverName":"bad"}]"#;
const NOT_STARTED: &str = "MCP 伺服器未啟動";

fn assert_blocked(s: &Sandbox, r: &Run, broken: &[&str], case: &str, safe_mode: bool) {
    let ran = [s.took("bad"), s.took("ok")];
    assert_eq!(ran, [false, false], "{case}：不得啟動 [bad, ok]\n{}", r.stderr);
    assert!(r.mcp_tools.is_empty(), "{case}：不得提供 MCP 工具 {:?}", r.mcp_tools);
    let expected_warnings = if safe_mode { 0 } else { 1 };
    assert_eq!(
        r.stderr.matches(NOT_STARTED).count(),
        expected_warnings,
        "{case}：警告應恰好 {expected_warnings} 次\n{}",
        r.stderr
    );
    if !safe_mode {
        let line = r.stderr.lines().find(|l| l.contains(NOT_STARTED)).unwrap();
        for file in broken {
            assert!(line.contains(&s.path(file)), "{case}：警告應含 {file}\n{line}");
        }
    }
}

/// 正常執行：`ok` 啟動且提供工具，`bad` 依 `bad_runs`，沒有警告。
fn assert_started(s: &Sandbox, r: &Run, bad_runs: bool, case: &str, safe_mode: bool) {
    let ran = [s.took("bad"), s.took("ok")];
    let expected_ran = if safe_mode { [false, false] } else { [bad_runs, true] };
    assert_eq!(ran, expected_ran, "{case}：啟動 [bad, ok]\n{}", r.stderr);
    let has = |server: &str| r.mcp_tools.iter().any(|t| t.starts_with(&format!("mcp__{server}__")));
    let expected_tools = if safe_mode { [false, false] } else { [bad_runs, true] };
    assert_eq!([has("bad"), has("ok")], expected_tools, "{case}：{:?}", r.mcp_tools);
    assert!(!r.stderr.contains(NOT_STARTED), "{case}\n{}", r.stderr);
}

/// D-414：managed 檔損毀時整個啟動中止，不只不啟動 MCP 伺服器。
fn assert_aborted(s: &Sandbox, args: &[&str], case: &str) {
    let out = s.cli(args);
    let shown = text(&out);
    assert_eq!(out.status.code(), Some(1), "{case}\n{shown}");
    assert!(shown.contains("未啟動：managed 設定") && shown.contains(&s.path("managed.json")), "{case}\n{shown}");
    assert_eq!([s.took("bad"), s.took("ok")], [false, false], "{case}");
}

// ---- AC-115-12、17：會話 ----

#[test]
fn ac12_control_valid_empty_or_missing_managed_file() {
    let s = Sandbox::new();
    assert_started(&s, &s.session(Ui::Print, &[], None), false, "正常", false);
    assert_started(&s, &s.session(Ui::Tui, &[], Some("ok")), false, "正常", false);
    s.put("managed.json", "{}");
    assert_started(&s, &s.session(Ui::Print, &[], None), true, "{}", false);
    std::fs::remove_file(s.root.join("managed.json")).unwrap();
    assert_started(&s, &s.session(Ui::Print, &[], None), true, "檔案不存在", false);
}

#[test]
fn ac12_broken_managed_file_starts_nothing_in_print() {
    let s = Sandbox::new();
    let middle = r#"{"deniedMcpServers":[{"serverName" "bad"}],"env":{}}"#;
    for text in [TRUNCATED, "not json at all", middle, "", "[]"] {
        s.put("managed.json", text);
        assert_aborted(&s, &["-p", "go"], text);
    }
}

#[test]
fn ac12_unreadable_managed_file_starts_nothing() {
    let s = Sandbox::new();
    let path = s.root.join("managed.json");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&path).is_ok() {
        return; // root 不受權限限制
    }
    assert_aborted(&s, &["-p", "go"], "權限 000");
}

/// 同時驗證 AC-115-17：修好後恢復。
#[test]
fn ac12_ac17_all_modes_then_repaired() {
    let s = Sandbox::new();
    for (ui, args) in [(Ui::Tui, &[][..]), (Ui::Print, &["--safe-mode"][..]), (Ui::Tui, &["--safe-mode"][..])] {
        let case = format!("{ui:?} {args:?}");
        let safe_mode = args.contains(&"--safe-mode");
        let expect_ok = matches!(ui, Ui::Tui);
        s.put("managed.json", TRUNCATED);
        let run: &[&str] = if matches!(ui, Ui::Print) { &["-p", "go"] } else { &["--interactive"] };
        assert_aborted(&s, &[args, run].concat(), &case);
        s.put("managed.json", DENY_BAD);
        let server = (expect_ok && !safe_mode).then_some("ok");
        assert_started(&s, &s.session(ui, args, server), false, &format!("修復後 {case}"), safe_mode);
    }
}

/// JSON 有效、只有某區段壞掉不算損毀（權限仍 fail-closed）。
#[test]
fn invalid_section_is_not_a_broken_file() {
    let s = Sandbox::new();
    s.put("managed.json", r#"{"permissions":[],"deniedMcpServers":[{"serverName":"bad"}]}"#);
    assert_started(&s, &s.session(Ui::Print, &[], None), false, "區段錯誤", false);
}

// ---- AC-115-13：各層 ----

#[test]
fn ac13_broken_file_in_any_layer() {
    for file in ["home/.ommd/settings.json", "home/.claude/settings.json", "proj/.claude/settings.json", "proj/ommd.json", "proj/.claude/settings.local.json"] {
        let s = Sandbox::new();
        s.put(file, TRUNCATED);
        assert_blocked(&s, &s.session(Ui::Print, &[], None), &[file], file, false);
    }
    let s = Sandbox::new();
    s.put("custom.json", TRUNCATED);
    let custom = s.path("custom.json");
    assert_blocked(&s, &s.session(Ui::Print, &["--settings", &custom], None), &["custom.json"], "OMMD_SETTINGS_FILE", false);
}

/// 因 `--setting-sources` 不載入的檔不算；managed 一律算。
#[test]
fn ac13_unselected_layer_is_ignored_but_managed_is_not() {
    let s = Sandbox::new();
    s.put("proj/.claude/settings.json", TRUNCATED);
    let args = ["--setting-sources", "user"];
    assert_started(&s, &s.session(Ui::Print, &args, None), false, "專案層未選取", false);
    s.put("managed.json", TRUNCATED);
    assert_aborted(&s, &[&args[..], &["-p", "go"]].concat(), "managed");
}

// ---- AC-115-14：伺服器來源 ----

#[test]
fn ac14_project_flag_and_plugin_servers() {
    let s = Sandbox::without_servers();
    s.put("proj/.mcp.json", ok_server(&s));
    s.put("home/.ommd/settings.json", r#"{"enabledMcpjsonServers":["ok"]}"#);
    assert_started(&s, &s.session(Ui::Print, &[], None), false, "對照 .mcp.json", false);
    s.put("managed.json", TRUNCATED);
    assert_aborted(&s, &["-p", "go"], ".mcp.json");

    let s = Sandbox::without_servers();
    s.put("flag.json", ok_server(&s));
    let flag = s.path("flag.json");
    for args in [&["--mcp-config", &flag][..], &["--strict-mcp-config", "--mcp-config", &flag][..]] {
        s.put("managed.json", DENY_BAD);
        assert_started(&s, &s.session(Ui::Print, args, None), false, "對照 --mcp-config", false);
        s.put("managed.json", TRUNCATED);
        assert_aborted(&s, &[args, &["-p", "go"]].concat(), "--mcp-config");
    }

    // ommd 目前不載入外掛的 mcpServers，沒有「會啟動」的對照組；此案例防止日後加入時繞過。
    let s = Sandbox::without_servers();
    s.put("plugin/.claude-plugin/plugin.json", json!({"name": "p", "mcpServers": {"ok": s.server("ok")}}));
    s.put("plugin/.mcp.json", ok_server(&s));
    s.put("plugin/sk/SKILL.md", "---\nname: sk\ndescription: d179\n---\nbody\n");
    s.put("managed.json", TRUNCATED);
    let plugin = s.path("plugin");
    assert_aborted(&s, &["--plugin-dir", &plugin, "-p", "go"], "外掛");
}

fn ok_server(s: &Sandbox) -> Value {
    json!({"mcpServers": {"ok": s.server("ok")}})
}

/// 損毀時不詢問 `.mcp.json` 核准，也不寫入選擇。
#[test]
fn broken_file_skips_project_approval() {
    let s = Sandbox::without_servers();
    s.put("proj/.mcp.json", ok_server(&s));
    s.put("managed.json", TRUNCATED);
    let out = s.cli(&["--interactive"]);
    assert_aborted(&s, &["--interactive"], "待核准");
    assert!(!text(&out).contains("[y/a/N]"), "不得詢問\n{}", text(&out));
    let state = std::fs::read_to_string(s.root.join("home/.ommd.json")).unwrap_or_default();
    assert!(!state.contains("McpjsonServers"), "不得寫入選擇：{state}");
}

// ---- AC-115-15：警告 ----

#[test]
fn ac15_one_warning_lists_every_file_and_stdout_stays_json() {
    let s = Sandbox::new();
    s.put("home/.ommd/settings.json", TRUNCATED);
    s.put("proj/.claude/settings.json", "");
    let r = s.session(Ui::Print, &["--output-format", "json"], None);
    assert_blocked(&s, &r, &["home/.ommd/settings.json", "proj/.claude/settings.json"], "兩個檔", false);
    serde_json::from_str::<Value>(&r.stdout).unwrap_or_else(|e| panic!("stdout 應為 JSON：{e}\n{}", r.stdout));
}

// ---- AC-115-16：子命令 ----

fn text(out: &Output) -> String {
    format!("{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

/// 非 managed 的檔損毀：查詢指令照常結束並註明未檢查，寫入指令照常。
fn assert_user_file_broken(s: &Sandbox, file: &str) {
    for args in [&["mcp", "list"][..], &["mcp", "get", "bad"][..], &["mcp", "get", "remote"][..]] {
        let out = s.cli(args);
        let shown = text(&out);
        assert_eq!(out.status.code(), Some(0), "{file} {args:?}\n{shown}");
        assert!(shown.contains("未檢查") && shown.contains(&s.path(file)), "{file} {args:?}\n{shown}");
    }
    let login = s.cli(&["mcp", "login", "remote", "--no-browser"]);
    assert_eq!(login.status.code(), Some(1), "{}", text(&login));
    assert!(String::from_utf8_lossy(&login.stderr).contains(&s.path(file)), "{}", text(&login));

    let add = s.cli(&["mcp", "add", "-s", "project", "new", "--", "true"]);
    assert!(add.status.success(), "{}", text(&add));
    let saved = || std::fs::read_to_string(s.root.join("proj/.mcp.json")).unwrap();
    assert!(saved().contains("\"new\""));
    let remove = s.cli(&["mcp", "remove", "new"]);
    assert!(remove.status.success(), "{}", text(&remove));
    assert!(!saved().contains("\"new\""));
}

#[test]
fn ac16_subcommands_do_not_connect() {
    for file in ["managed.json", "home/.ommd/settings.json"] {
        let managed = file == "managed.json";
        let s = Sandbox::without_servers();
        let (port, hits) = start_stub();
        // 健康檢查不帶設定的 env，因此不用 `s.server`。
        let bad = json!({"type": "stdio", "command": "touch", "args": [s.path("ran-bad")]});
        let remote = json!({"type": "http", "url": format!("http://127.0.0.1:{port}/mcp")});
        s.put("home/.claude.json", json!({"mcpServers": {"bad": bad, "remote": remote}}));
        let hit_count = || hits.lock().unwrap().len();
        s.cli(&["mcp", "list"]);
        assert!(hit_count() > 0, "對照：檔案正常時 list 會連線");
        s.put("managed.json", "{}");
        s.cli(&["mcp", "get", "bad"]);
        assert!(s.took("bad"), "對照：檔案正常時 get 會啟動程式");

        s.put(file, TRUNCATED);
        let before = hit_count();
        if managed {
            for args in [&["mcp", "list"][..], &["mcp", "get", "bad"], &["mcp", "login", "remote", "--no-browser"], &["mcp", "add", "-s", "project", "new", "--", "true"]] {
                let out = s.cli(args);
                assert_eq!(out.status.code(), Some(1), "{args:?}\n{}", text(&out));
                assert!(text(&out).contains(&s.path(file)), "{args:?}\n{}", text(&out));
            }
            assert!(!s.root.join("proj/.mcp.json").exists());
        } else {
            assert_user_file_broken(&s, file);
        }

        assert_eq!((hit_count(), s.took("bad")), (before, false), "{file}：不得連線或啟動程式");
    }
}
