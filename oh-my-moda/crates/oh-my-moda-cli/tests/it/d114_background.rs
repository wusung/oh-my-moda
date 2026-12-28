//! D-114（FR-293-14、16）：背景工作階段與 `attach` 的信任判定。
#![cfg(unix)]

use crate::d114_support::pty::{Pty, ENTER};
use crate::d114_support::*;
use crate::d114_support;

#[test]
fn ac15_background_without_terminal_is_refused() {
    for args in [&["--background"][..], &["--background", "hi"], &["--bg", "doctor"]] {
        let sb = Sandbox::new();
        let r = sb.run(args);
        assert_eq!((r.code, r.stderr), (Some(1), no_terminal_text(&sb.path("proj"))), "{args:?}");
        assert!(sb.records().is_empty(), "{args:?}");
    }
    let sb = Sandbox::new();
    let r = sb.run(&["--trust-workspace", "--bg", "doctor"]);
    assert_eq!((r.code, sb.records().len()), (Some(0), 1), "{}", r.stderr);
}

#[test]
fn background_dialog_no_creates_nothing_and_yes_starts() {
    let sb = Sandbox::new();
    let mut pty = Pty::start(&sb, &["--background", "hi"]);
    pty.wait_dialog(DIALOG);
    pty.send(ENTER);
    assert_eq!((pty.exit_code(), sb.records().len()), (Some(1), 0), "{}", pty.text());

    let mut pty = Pty::start(&sb, &["--background", "hi"]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    assert_eq!(pty.exit_code(), Some(0), "{}", pty.text());
    wait_for("背景工作階段送出請求", || sb.hits() > 0);
    let record = &sb.records()[0];
    assert_eq!(record["trust"]["level"], "exact", "{record}");
    assert_eq!(record["trust"]["folder"], sb.path("proj").display().to_string());
}

/// 紀錄的識別碼不得傳給 hook。
#[test]
fn record_id_is_not_inherited_by_children() {
    let sb = Sandbox::new();
    let dump = sb.path("hook.env");
    let command = format!("env > '{0}.tmp' && mv '{0}.tmp' '{0}'", dump.display());
    let hooks = serde_json::json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": command}]}]}});
    sb.write("home/.ommd/settings.json", &hooks.to_string());
    sb.background(&["--trust-workspace", "hi"]);
    wait_for("hook 執行", || dump.exists());
    let env = std::fs::read_to_string(dump).unwrap();
    assert!(env.contains("HOME=") && !env.contains("OMMD_BG_") && !env.contains("OMMD_TRUST"), "{env}");
}

/// 只信任上層、沒有終端機：照常啟動，忽略 allow 並印警告。
#[test]
fn parent_only_background_starts_with_warning() {
    let mut sb = Sandbox::new();
    sb.trust(&["proj"]);
    sb.write("proj/sub/.claude/settings.json", ALLOW_MKDIR);
    sb.cwd("proj/sub");
    let id = sb.background(&[RUN_MKDIR]);
    let shown = std::fs::read_to_string(sb.path("bg.log")).unwrap();
    assert!(shown.contains(&ignored_text("1 permissions.allow entry", ".claude/settings.json")), "{shown}");
    assert_eq!(sb.record(&id)["trust"]["level"], "parent");
    wait_for("工作階段結束", || sb.record(&id)["status"] == "exited");
    assert!(!sb.made().exists());
}

/// 已結束、以單次信任啟動的工作階段。
fn finished(sb: &Sandbox) -> String {
    let id = sb.background(&["--trust-workspace", "hi"]);
    wait_for("工作階段結束", || sb.record(&id)["status"] == "exited");
    id
}

#[test]
fn ac21_attach_reuses_run_trust() {
    let sb = Sandbox::new();
    let id = finished(&sb);
    assert_eq!(sb.trust_list(), "");
    let mut pty = Pty::start(&sb, &["attach", &id]);
    // 第一次出現在背景輸出，第二次才是接回後的互動畫面。
    pty.wait_until("互動畫面", |t| t.matches(READY).count() >= 2);
    assert!(!pty.text().contains("Trust this folder"), "{}", pty.text());
}

/// 未信任、執行中的工作階段（D-118：`--bg -p` 衝突，改用 `--bg --trust-workspace` 建立後，
/// 再把紀錄的信任設為未信任，模擬舊的 `--bg -p` 略過信任判定的行為）。
fn untrusted_running() -> (Sandbox, String) {
    let sb = Sandbox::new();
    let settings = serde_json::json!({
        "permissions": {"allow": ["Bash(mkdir:*)"]},
        "statusLine": {"type": "command", "command": sb.touch("project-status")},
    });
    sb.write("proj/.claude/settings.json", &settings.to_string());
    let id = sb.background(&["--trust-workspace", &format!("{SLOW} {RUN_MKDIR}")]);
    wait_for("送出請求", || sb.hits() > 0);
    // 紀錄改為未信任，使 attach 會詢問（D-118：--bg -p 已不再略過信任）。
    sb.edit_record(&id, |r| {
        r["trust"] = serde_json::json!({
            "level": "untrusted",
            "folder": sb.path("proj").to_string_lossy(),
        });
    });
    (sb, id)
}

#[test]
fn ac22_attach_to_untrusted_session_asks() {
    let (sb, id) = untrusted_running();
    let (pid, before) = (sb.pid(&id), sb.record(&id));

    let r = sb.run(&["attach", &id]);
    assert_eq!((r.code, r.stdout.as_str()), (Some(1), ""));
    assert_eq!(r.stderr, no_terminal_text(&sb.path("proj")));

    let mut pty = Pty::start(&sb, &["attach", &id]);
    pty.wait_dialog(DIALOG);
    pty.send(ENTER);
    assert_eq!(pty.exit_code(), Some(1), "{}", pty.text());
    assert!(alive(pid));
    assert_eq!((sb.record(&id), sb.marks()), (before, vec![]));

    let mut pty = Pty::start(&sb, &["attach", &id]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    wait_for("更新紀錄", || sb.record(&id)["trust"]["level"] == "exact");
    pty.wait_text("is still running");
    sb.release();
    pty.wait_text(READY);
    assert!(!sb.made().exists(), "執行中的背景行程維持啟動時的判定：{}", pty.text());
    drop(pty);

    let mut pty = Pty::start(&sb, &["attach", &id]);
    pty.wait_text(READY);
    assert!(!pty.text().contains(DIALOG));
}

/// 升級前的紀錄：沒有信任欄位；命令列裡的旗標也不算數。
#[test]
fn ac22_record_without_trust_field_asks() {
    let sb = Sandbox::new();
    let id = finished(&sb);
    sb.edit_record(&id, |r| {
        r.as_object_mut().unwrap().remove("trust");
        r["argv"] = serde_json::json!(["--trust-workspace", "--background", "hi"]);
    });
    let mut pty = Pty::start(&sb, &["attach", &id]);
    pty.wait_dialog(DIALOG);
}

#[test]
fn ac23_attach_from_another_folder_rebinds_the_record() {
    let mut sb = Sandbox::new();
    let id = finished(&sb);
    std::fs::rename(sb.path("proj"), sb.path("moved")).unwrap();
    sb.cwd("other");
    let mut pty = Pty::start(&sb, &["attach", &id]);
    pty.wait_dialog(DIALOG);
    let other = sb.path("other").display().to_string();
    assert!(pty.text().contains(&other), "{}", pty.text());
    pty.choose_yes();
    wait_for("更新紀錄", || sb.record(&id)["trust"]["folder"] == other.as_str());
    drop(pty);
    std::fs::rename(sb.path("moved"), sb.path("proj")).unwrap();
    let record = sb.record(&id);
    assert_eq!((record["cwd"].as_str(), record["trust"]["level"].as_str()), (Some(other.as_str()), Some("exact")));
}

/// AC-293-23: 把資料夾改回原名後，從原資料夾執行 attach，必須再次詢問
/// （紀錄的 trust.folder 與目前資料夾不同，不以紀錄路徑優先）。
#[test]
fn ac23_attach_after_rename_back_reasks() {
    let mut sb2 = Sandbox::new();
    let id2 = finished(&sb2);
    std::fs::rename(sb2.path("proj"), sb2.path("moved")).unwrap();
    sb2.cwd("other");
    let mut pty = Pty::start(&sb2, &["attach", &id2]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    wait_for("更新紀錄", || sb2.record(&id2)["trust"]["folder"] == sb2.path("other").display().to_string());
    drop(pty);
    // 把 moved 改回 proj（原名），從 proj 執行 attach：trust.folder 是 other，folder 是 proj
    std::fs::rename(sb2.path("moved"), sb2.path("proj")).unwrap();
    sb2.cwd("proj");
    let mut pty2 = Pty::start(&sb2, &["attach", &id2]);
    pty2.wait_dialog(DIALOG);
    let proj = sb2.path("proj").display().to_string();
    assert!(pty2.text().contains(&proj), "{}", pty2.text());
    pty2.send(ENTER);
    assert_eq!(pty2.exit_code(), Some(1), "{}", pty2.text());
    let record = sb2.record(&id2);
    assert_eq!(record["trust"]["folder"].as_str(), Some(sb2.path("other").display().to_string().as_str()));
}

/// 紀錄為「只信任上層」且路徑相同：不詢問。
#[test]
fn attach_parent_only_does_not_ask() {
    let mut sb = Sandbox::new();
    sb.trust(&["proj"]);
    sb.write("proj/sub/.claude/settings.json", ALLOW_MKDIR);
    sb.cwd("proj/sub");
    let id = sb.background(&["hi"]);
    wait_for("工作階段結束", || sb.record(&id)["status"] == "exited");
    let mut pty = Pty::start(&sb, &["attach", &id]);
    pty.wait_until("互動畫面", |t| t.matches(READY).count() >= 2);
    let text = pty.text();
    assert!(!text.contains("Trust this folder") && !text.contains(PARENT_DIALOG), "{text}");
}
