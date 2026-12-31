//! D-378：專案層、local 層的 `plansDirectory` 不得指到專案外（寫入與保留期清理）。
//! D-379、D-135：計畫檔豁免只適用預設目錄與不受保護的目錄，且要求目標是只有一個名稱的一般檔。
//! `-p` 端到端；HOME 與 cwd 都是測試自己的目錄。每個「不寫」都有只差一個條件的「寫入」對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{blocks, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::process::Stdio;
use std::time::{Duration, SystemTime};

const SESSION: &str = "d3780000-0000-4000-8000-000000000378";
const OTHER: &str = "d3780000-0000-4000-8000-000000000000";
const WARNING: &str = "專案層設定的計畫目錄不得在專案之外";

#[derive(Clone, Copy)]
enum Layer {
    User,
    Project,
    Local,
}

fn file_name(session: &str) -> String {
    format!("{session}-1.md")
}

fn put_settings(sb: &Sandbox, layer: Layer, permissions: Value) {
    let rel = match layer {
        Layer::User => "home/.ommd/settings.json",
        Layer::Project => "proj/.claude/settings.json",
        Layer::Local => "proj/.claude/settings.local.json",
    };
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, json!({"permissions": permissions}).to_string()).unwrap();
}

/// 執行一次 `-p`；`call` 為模型第一次回的工具呼叫。回傳（stderr, 送回模型的工具結果）。
fn run(sb: &Sandbox, mode: &str, call: Option<Value>) -> (String, String) {
    let replies = call.iter().map(|c| Reply::Json(vec![c.clone()])).chain([Reply::Json(vec![text("DONE")])]).collect();
    let (stub, port) = Stub::start(replies);
    let args = ["--permission-mode", mode, "--session-id", SESSION, "-p", "go"];
    let out = sb.command(port, &args).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{stderr}");
    let result = call.map(|_| {
        let results = blocks(&stub.request(2)).into_iter().map(|(_, b)| b).filter(|b| b["type"] == "tool_result");
        results.last().expect("第二次請求沒有工具結果")["content"].to_string()
    });
    (stderr, result.unwrap_or_default())
}

/// 寫 `rel`（相對於沙盒根），回傳檔案是否被寫入與 stderr。
fn write(sb: &Sandbox, mode: &str, rel: &str) -> (bool, String) {
    let path = sb.path(rel);
    let call = json!({"type": "tool_use", "id": "t1", "name": "write", "input": {"path": path, "content": "new"}});
    let (stderr, result) = run(sb, mode, Some(call));
    let written = std::fs::read_to_string(&path).is_ok_and(|s| s == "new");
    eprintln!("{rel}: written={written} {result}");
    (written, stderr)
}

fn sandbox(dirs: &[&str]) -> Sandbox {
    let sb = Sandbox::new();
    for dir in dirs {
        std::fs::create_dir_all(sb.path(dir)).unwrap();
    }
    sb
}

/// 指到專案外的三種寫法；`rel` 為計畫檔實際所在（相對於沙盒根）。
fn outside(sb: &Sandbox, form: &str) -> String {
    match form {
        "absolute" => sb.path("outside").to_string_lossy().into_owned(),
        "dotdot" => "../outside".to_string(),
        _ => {
            std::os::unix::fs::symlink(sb.path("outside"), sb.path("proj/link")).unwrap();
            "link".to_string()
        }
    }
}

#[test]
fn d378_project_layers_cannot_point_outside_the_project() {
    let target = format!("outside/{}", file_name(SESSION));
    for layer in [Layer::Project, Layer::Local] {
        for form in ["absolute", "dotdot", "symlink"] {
            let sb = sandbox(&["outside"]);
            put_settings(&sb, layer, json!({"plansDirectory": outside(&sb, form)}));
            let (written, stderr) = write(&sb, "plan", &target);
            assert!(!written && !sb.path(&target).exists(), "{form}");
            assert_eq!(stderr.matches(WARNING).count(), 1, "{form}: {stderr}");
        }
    }
    // 對照：同樣的值寫在使用者層會生效（經專案內連結指到外面另由 FR-203-06 擋下，不在此列）。
    for form in ["absolute", "dotdot"] {
        let sb = sandbox(&["outside"]);
        put_settings(&sb, Layer::User, json!({"plansDirectory": outside(&sb, form)}));
        let (written, stderr) = write(&sb, "plan", &target);
        assert!(written && !stderr.contains(WARNING), "{form}: {stderr}");
    }
    // 對照：專案內的相對路徑在專案層生效。
    for layer in [Layer::Project, Layer::Local] {
        let sb = sandbox(&["proj/docs/plans"]);
        put_settings(&sb, layer, json!({"plansDirectory": "docs/plans"}));
        let (written, stderr) = write(&sb, "plan", &format!("proj/docs/plans/{}", file_name(SESSION)));
        assert!(written && !stderr.contains(WARNING), "{stderr}");
    }
}

#[test]
fn d378_cleanup_does_not_follow_a_project_setting_outside() {
    for (layer, survives) in [(Layer::Project, true), (Layer::Local, true), (Layer::User, false)] {
        let sb = sandbox(&["outside"]);
        let old = sb.path(&format!("outside/{}", file_name(OTHER)));
        std::fs::write(&old, "old").unwrap();
        let age = SystemTime::now() - Duration::from_secs(90 * 86_400);
        std::fs::File::options().write(true).open(&old).unwrap().set_modified(age).unwrap();
        put_settings(&sb, layer, json!({"plansDirectory": sb.path("outside")}));
        run(&sb, "default", None);
        assert_eq!(old.exists(), survives);
    }
}

#[test]
fn d379_protected_plan_directories_are_not_exempt() {
    for (dir, written) in [("proj/.git/plans", false), ("proj/.moda/plans", false), ("proj/docs/plans", true)] {
        let sb = sandbox(&[dir]);
        put_settings(&sb, Layer::User, json!({"plansDirectory": sb.path(dir)}));
        assert_eq!(write(&sb, "plan", &format!("{dir}/{}", file_name(SESSION))).0, written, "{dir}");
    }
    let sb = sandbox(&["home/.moda/plans"]);
    assert!(write(&sb, "plan", &format!("home/.moda/plans/{}", file_name(SESSION))).0, "預設目錄");
}

/// 預設目錄在受保護的 `.moda` 內：只有本會話、單一名稱的計畫檔能讓 allow 規則生效。
#[test]
fn d135_default_plan_file_exemption_in_accept_edits() {
    for (session, linked, expected) in [(SESSION, false, true), (OTHER, false, false), (SESSION, true, false)] {
        let sb = sandbox(&["home/.moda/plans"]);
        put_settings(&sb, Layer::User, json!({"allow": ["Write"]}));
        let rel = format!("home/.moda/plans/{}", file_name(session));
        if linked {
            std::fs::write(sb.path("proj/victim.txt"), "old").unwrap();
            std::fs::hard_link(sb.path("proj/victim.txt"), sb.path(&rel)).unwrap();
        }
        assert_eq!(write(&sb, "acceptEdits", &rel).0, expected, "session={session} linked={linked}");
    }
}
