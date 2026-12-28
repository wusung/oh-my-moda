//! D-268（安全）：`--settings` 無法使用時結束，不會略過其中的 deny 照常執行；取路徑的旗標以啟動目錄解析。
//! 行內 JSON 的存放在 `d268_inline_settings.rs`。
#![cfg(unix)]

use crate::d114_support::{alive, Run, SLOW};
use crate::d235_support::*;
use crate::d248_support::*;
use crate::d251_support::Chat;
use serde_json::json;
use std::os::unix::fs::PermissionsExt;
use crate::d248_support;
use crate::d114_support;
use crate::d235_support;
use crate::d251_support;

const DENY: &str = r#"{"permissions":{"deny":["Bash"]}}"#;

fn new_bg() -> Bg {
    let mut bg = Bg::new();
    let tmp = bg.str("tmp");
    bg.repos.0.env("TMPDIR", &tmp); // 未修正的程式把行內 JSON 寫到這裡，不碰真實的 /tmp
    bg.write("proj/s.json", DENY);
    bg.write("x/s.json", DENY);
    bg
}

fn touch(bg: &Bg) -> Call {
    bash(&format!("touch '{}'", bg.str("ran")))
}

/// Bash 被設定拒絕，命令沒有執行。
#[track_caller]
fn assert_denied(bg: &Bg, out: &Out, case: &str) {
    assert_eq!(out.results.len(), 1, "{case}：{}", out.stderr);
    out.err(0);
    assert!(!bg.exists("ran"), "{case}：Bash 已執行");
}

/// 前景 `-p`，回傳工具結果。
#[track_caller]
fn foreground(bg: &mut Bg, args: &[&str], calls: Vec<Call>) -> Out {
    bg.script(calls);
    let run = bg.run_in("proj", &[args, &["-p", "hi"]].concat());
    assert_eq!(run.code, Some(0), "{args:?}：{}", run.stderr);
    bg.results(run.stderr)
}

// ---- L1 ----

#[test]
fn l1_relative_settings_use_the_launch_directory() {
    let mut bg = new_bg();
    let absolute = bg.str("proj/s.json");
    for (i, path) in ["s.json", "./s.json", "../x/s.json", &absolute].iter().enumerate() {
        for worktree in [true, false] {
            let case = format!("{path} worktree={worktree}");
            let (fg, back) = (format!("--worktree=f{i}"), format!("--worktree=b{i}"));
            let with = |flag| if worktree { vec![flag, "--settings", path] } else { vec!["--settings", path] };
            let call = vec![touch(&bg)];
            let out = foreground(&mut bg, &with(&fg), call);
            assert_denied(&bg, &out, &case);

            let call = vec![touch(&bg)];
            let done = bg.background_in("proj", &[&with(&back)[..], &["hi"]].concat(), call);
            assert_denied(&bg, &done.out, &case);
            let call = vec![touch(&bg)];
            let again = bg.respawn(&done.id, call);
            assert_denied(&bg, &again.out, &case);
        }
    }
    // 對照：沒有設定時 Bash 會執行。
    let call = vec![touch(&bg)];
    foreground(&mut bg, &[], call).ok(0);
    assert!(bg.exists("ran"));
}

// ---- L2 ----

/// 沒有開始：結束碼 1，沒有請求、worktree、分支與背景工作紀錄。
#[track_caller]
fn assert_not_started(bg: &Bg, run: &Run, case: &str) {
    assert_eq!(run.code, Some(1), "{case}：{}{}", run.stdout, run.stderr);
    assert!(run.stderr.starts_with("Error: ") && !run.stdout.contains(STARTED), "{case}：{}{}", run.stdout, run.stderr);
    assert_eq!((bg.model_requests(), bg.added().len(), bg.records().len()), (0, 0, 0), "{case}");
    assert!(!bg.has_branch("foo"), "{case}");
}

#[test]
fn l2_unusable_settings_stop_before_anything_starts() {
    let mut bg = new_bg();
    bg.write("proj/secret.json", DENY);
    std::fs::set_permissions(bg.path("proj/secret.json"), PermissionsExt::from_mode(0o000)).unwrap();
    let unreadable = std::fs::read(bg.path("proj/secret.json")).is_err(); // root 讀得到
    let cases = [
        ("missing.json", "missing.json"),
        (".git", ".git"),
        ("secret.json", "secret.json"),
        (r#"{"permissions":{"deny":["Bash"]}"#, "JSON"),
        (r#""permissions":{"deny":["Bash"]}}"#, "JSON"),
    ];
    for (value, shown) in cases.into_iter().filter(|(value, _)| unreadable || *value != "secret.json") {
        for mode in [&["-p", "hi"][..], &["--worktree", "foo", "-p", "hi"], &["--background", "--worktree", "foo", "hi"]] {
            let call = vec![touch(&bg)];
            bg.script(call);
            let run = bg.run_in("proj", &[&["--settings", value], mode].concat());
            assert_not_started(&bg, &run, &format!("{value} {mode:?}"));
            assert!(run.stderr.contains(shown), "{value}：{}", run.stderr);
        }
    }
}

/// 代理檢查（D-245）讀得到以相對路徑指定的設定，而且早於建立 worktree。
#[test]
fn l2_proxy_check_reads_relative_settings() {
    let mut bg = new_bg();
    bg.write("x/proxy.json", r#"{"env":{"HTTPS_PROXY":"http://["}}"#);
    for mode in [&["-p", "hi"][..], &["--background", "hi"]] {
        bg.script(vec![]);
        let run = bg.run_in("proj", &[&["--worktree", "foo", "--settings", "../x/proxy.json"], mode].concat());
        assert_eq!((run.code, bg.model_requests(), bg.added().len(), bg.records().len()), (Some(1), 0, 0, 0), "{}", run.stderr);
        assert!(run.stderr.contains("HTTPS_PROXY") && !bg.has_branch("foo"), "{}", run.stderr);
    }
}

/// 檔案存在但內容損壞：維持 fail-closed，不直接結束。
#[test]
fn l2_damaged_settings_still_fail_closed() {
    let mut bg = new_bg();
    bg.write("proj/bad.json", r#"{"permissions":"#);
    let call = vec![touch(&bg)];
    let out = foreground(&mut bg, &["--worktree", "foo", "--settings", "bad.json"], call);
    assert_denied(&bg, &out, "損壞");
}

/// 需要的檔案已刪除時 `respawn` 報錯，舊行程繼續執行。
#[test]
fn l2_failed_respawn_keeps_the_old_process() {
    for (flag, file) in [("--settings", "s.json"), ("--mcp-config", "m.json"), ("--config", "c.json")] {
        let r = Repos::new();
        r.write("proj/s.json", DENY);
        r.write("proj/m.json", r#"{"mcpServers":{}}"#);
        r.write("proj/c.json", r#"{"max_tokens":"1234"}"#);
        let id = r.background(&["--worktree", "foo", flag, file, SLOW]);
        let old = r.pid(&id);
        std::fs::remove_file(r.path(&format!("proj/{file}"))).unwrap();
        let run = r.run(&["respawn", &id]);
        assert_eq!(run.code, Some(1), "{flag}：{}{}", run.stdout, run.stderr);
        assert!(run.stderr.starts_with("Error: "), "{flag}：{}", run.stderr);
        assert!(alive(old) && r.pid(&id) == old, "{flag}");
    }
}

// ---- L3 ----

#[test]
fn l3_other_flags_use_the_launch_directory() {
    let mut bg = new_bg();
    bg.write("lib/keep", "");
    bg.write("proj/c.json", r#"{"max_tokens":"1234"}"#);
    bg.write("proj/m.json", r#"{"mcpServers":{"srv":{"command":"false"}}}"#);
    bg.write("proj/a.json", r#"{"name":"mine","description":"d","prompt":"p"}"#);
    bg.write("proj/schema.json", r#"{"type":"object"}"#);
    bg.write("proj/plug/.claude-plugin/plugin.json", r#"{"name":"plug","version":"1.0.0"}"#);
    bg.write("proj/plug/skills/demo/SKILL.md", "---\nname: demo\ndescription: d\n---\nhi\n");
    let flags = [
        "--config", "c.json", "--mcp-config", "m.json", "--strict-mcp-config", "--plugin-dir", "plug", "--add-dir", "../lib",
        "--agents", "a.json", "--agents-file", "--debug-file", "d.log", "--permission-mode", "acceptEdits",
    ];
    let loaded = "loaded 1 MCP server(s)";
    // 前景與背景：`--add-dir` 使 acceptEdits 可以寫入，其他旗標的檔案不存在時會結束。
    let call = vec![bg.write_call("lib/fg")];
    let out = foreground(&mut bg, &[&["--worktree", "fg", "--json-schema", "schema.json"], &flags[..]].concat(), call);
    out.ok(0);
    assert!(out.stderr.contains(loaded), "{}", out.stderr);
    assert_eq!(bg.max_tokens(), [1234]);

    let call = vec![bg.write_call("lib/bg")];
    let done = bg.background_in("proj", &[&["--worktree", "bg"], &flags[..], &["hi"]].concat(), call);
    done.out.ok(0);
    assert!(done.out.stderr.contains(loaded), "{}", done.out.stderr);
    assert_eq!(bg.max_tokens(), [1234]);

    let call = vec![bg.write_call("lib/again")];
    bg.respawn(&done.id, call).out.ok(0);
    for tree in ["fg", "bg"] {
        assert!(!bg.exists(&format!("proj/.ommd-worktrees/{tree}/d.log")), "{tree}");
    }
    assert!(bg.exists("proj/d.log"));
}

#[test]
fn l3_settings_from_the_environment_use_the_launch_directory() {
    for name in ["OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE"] {
        let mut bg = new_bg();
        bg.repos.0.env(name, "s.json");
        let call = vec![touch(&bg)];
        let out = foreground(&mut bg, &["--worktree", "fg"], call);
        assert_denied(&bg, &out, name);
        let call = vec![touch(&bg)];
        let done = bg.background_in("proj", &["--worktree", "bg", "hi"], call);
        assert_denied(&bg, &done.out, name);
    }
}

/// 訊息保留使用者的寫法，與前景模式原本的文字相同。
#[test]
fn l3_missing_files_are_reported_in_the_foreground() {
    let mut bg = new_bg();
    for (flag, message) in [
        ("--mcp-config", "Error: --mcp-config: --mcp-config file does not exist: gone\n"),
        ("--plugin-dir", "Error: --plugin-dir: plugin path does not exist: gone\n"),
    ] {
        // 前景保留 -p（無 --background 不衝突）；--background 兩種不帶 -p（與 --bg 衝突）。
        for mode in [&["--background"][..], &["--background", "--worktree", "foo"], &["--worktree", "foo", "-p"]] {
            bg.script(vec![]);
            let run = bg.run_in("proj", &[mode, &[flag, "gone", "hi"]].concat());
            assert_not_started(&bg, &run, &format!("{flag} {mode:?}"));
            assert_eq!(run.stderr, message, "{mode:?}");
        }
    }
    // 對照：`--safe-mode` 不載入外掛，不存在也照常執行。
    bg.background_in("proj", &["--safe-mode", "--plugin-dir", "gone", "hi"], vec![]);
}

// ---- L5 ----

#[test]
fn l5_invalid_inline_json_is_not_printed() {
    let mut bg = new_bg();
    let log = bg.str("debug.log");
    for value in [r#"{"env":{"K":"sk-fake-d268"}"#, r#""env":{"K":"sk-fake-d268"}}"#, r#"{"env": sk-fake-d268}"#] {
        let run = bg.run_in("proj", &["--settings", value, "--debug-file", &log, "-p", "hi"]);
        assert_eq!(run.code, Some(1), "{value}");
        let debug = std::fs::read_to_string(&log).unwrap_or_default();
        assert!([&run.stdout, &run.stderr, &debug].iter().all(|text| !text.contains("sk-fake-d268")), "{}{debug}", run.stderr);
    }
}

// ---- L6 ----

#[test]
fn l6_interactive_session_applies_relative_settings() {
    let r = Repos::new();
    r.write("proj/s.json", &json!({"permissions": {"deny": ["Bash"]}}).to_string());
    let mut chat = Chat::start(&r, "proj", &["--worktree", "side", "--settings", "s.json"]);
    let out = chat.turn(vec![bash(&format!("touch '{}'", r.str("ran")))]);
    out.err(0);
    assert!(!r.exists("ran"));
}
