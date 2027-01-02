//! D-416／REQ-167 FR-167-14：狀態列命令受 `disableAllHooks`、`allowManagedHooksOnly` 限制。
//!
//! 在 PTY 上執行真正的 ommd，狀態列命令以標記檔記錄是否執行。
#![cfg(target_os = "linux")]

use crate::d217_support;
use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::time::Duration;

/// 會建立 `proj/<marker>` 的 `statusLine` 設定。
fn status(sb: &Sandbox, marker: &str) -> Value {
    let path = sb.path("proj").join(marker);
    json!({"statusLine": {"type": "command", "command": format!("touch '{}'; echo {marker}", path.display())}})
}

fn merged(mut base: Value, extra: &Value) -> Value {
    for (key, value) in extra.as_object().into_iter().flatten() {
        base[key] = value.clone();
    }
    base
}

fn write(sb: &Sandbox, rel: &str, value: &Value) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, value.to_string()).unwrap();
}

/// 送出一則並等回覆；之後的狀態列命令有時間執行。
fn turn(tui: &mut Tui, text: &str, stub: &Stub) {
    let n = stub.received() + 1;
    let answered = tui.count("END");
    tui.send(&format!("{text}\r"));
    stub.request(n);
    tui.wait_count("END", answered + 1);
    std::thread::sleep(Duration::from_millis(1500));
}

/// 啟動並完成一個回合，回傳使用者與 managed 的狀態列命令有沒有執行，以及畫面輸出。
fn ran(sb: &Sandbox, args: &[&str]) -> (bool, bool, String) {
    let (stub, port) = Stub::start(Vec::new());
    let mut tui = Tui::start(sb, port, BAR, args);
    turn(&mut tui, "go", &stub);
    (sb.ran("user_ran"), sb.ran("managed_ran"), tui.raw())
}

/// `user`、`managed` 併入狀態列設定以外的鍵；`managed_line` 決定 managed 是否設定狀態列。
fn sandbox(user: Value, managed: Value, managed_line: bool) -> Sandbox {
    let sb = Sandbox::new();
    sb.settings(merged(status(&sb, "user_ran"), &user));
    let managed = if managed_line { merged(status(&sb, "managed_ran"), &managed) } else { managed };
    write(&sb, "managed.json", &managed);
    sb
}

#[test]
fn d416_managed_disable_all_hooks_stops_every_status_line() {
    let disable = json!({"disableAllHooks": true});
    for managed_line in [true, false] {
        let (user, managed, _) = ran(&sandbox(json!({}), disable.clone(), managed_line), &[]);
        assert!(!user && !managed, "managed_line={managed_line}");
    }
    let (user, managed, _) = ran(&sandbox(json!({}), json!({}), true), &[]);
    assert!(!user && managed);
    let (user, _, _) = ran(&sandbox(json!({}), json!({}), false), &[]);
    assert!(user);
}

/// 受限時只執行 managed 的狀態列；managed 沒有設定時停用且不警告。
fn assert_managed_only(user: &Value, managed: &Value, args: &[&str], local: Option<&Value>, custom: Option<&Value>) {
    for managed_line in [true, false] {
        let sb = sandbox(user.clone(), managed.clone(), managed_line);
        if let Some(local) = local {
            write(&sb, "proj/.claude/settings.local.json", local);
        }
        let mut args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        if let Some(custom) = custom {
            write(&sb, "custom.json", custom);
            args.extend(["--settings".to_string(), sb.path("custom.json").display().to_string()]);
        }
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let (user_ran, managed_ran, screen) = ran(&sb, &args);
        assert!(!user_ran, "managed_line={managed_line}: 使用者的狀態列不得執行\n{screen}");
        assert_eq!(managed_ran, managed_line, "{screen}");
        assert!(!screen.contains("statusLine"), "{screen}");
    }
}

#[test]
fn d416_allow_managed_hooks_only() {
    assert_managed_only(&json!({}), &json!({"allowManagedHooksOnly": true}), &[], None, None);
}

#[test]
fn d416_non_managed_disable_all_hooks() {
    let disable = json!({"disableAllHooks": true});
    assert_managed_only(&disable, &json!({}), &[], None, None);
    assert_managed_only(&json!({}), &json!({}), &[], Some(&disable), None);
    assert_managed_only(&json!({}), &json!({}), &[], None, Some(&disable));
}

#[test]
fn d416_project_false_does_not_lift_user_disable() {
    let sb = sandbox(json!({"disableAllHooks": true}), json!({}), false);
    write(&sb, "proj/.claude/settings.json", &json!({"disableAllHooks": false}));
    assert!(!ran(&sb, &[]).0);
}

/// 會話中改 `statusLine.command`：重讀後仍受限。
#[test]
fn d416_reload_keeps_the_restriction() {
    for disabled in [true, false] {
        let sb = sandbox(json!({"disableAllHooks": disabled}), json!({}), false);
        let (stub, port) = Stub::start(Vec::new());
        let mut tui = Tui::start(&sb, port, BAR, &[]);
        turn(&mut tui, "go", &stub);
        sb.settings(merged(status(&sb, "changed_ran"), &json!({"disableAllHooks": disabled})));
        turn(&mut tui, "again", &stub);
        turn(&mut tui, "more", &stub);
        assert_eq!(sb.ran("changed_ran"), !disabled, "disabled={disabled}\n{}", tui.screen());
    }
}

#[test]
fn d416_bare_still_runs_the_user_status_line() {
    let (user, _, screen) = ran(&sandbox(json!({}), json!({}), false), &["--bare"]);
    assert!(user, "{screen}");
}
