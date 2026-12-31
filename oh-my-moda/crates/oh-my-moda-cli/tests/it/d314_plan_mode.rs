//! D-314（REQ-203 AC-203-01、AC-203-05）：plan 模式的工具判定，`-p` 端到端。
//!
//! 模型是 stub：第一次回一個工具呼叫，之後回文字。斷言看兩件事：檔案有沒有改變，以及第二次請求中送回模型的
//! 工具結果。每個「沒有執行」都有對照組（同一呼叫在 default 模式加 allow 會執行）。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{bash, blocks, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};

const PLAN_TEXT: &str = "while in plan mode.";
const SESSION: &str = "d3140000-0000-4000-8000-000000000314";

/// 送回模型的工具結果。
struct Outcome {
    text: String,
    is_error: bool,
}

fn write(path: &str) -> Value {
    json!({"type": "tool_use", "id": "t1", "name": "write", "input": {"path": path, "content": "new"}})
}

fn edit(path: &str) -> Value {
    json!({"type": "tool_use", "id": "t1", "name": "edit", "input": {"path": path, "old_string": "old", "new_string": "new"}})
}

fn path_of(sb: &Sandbox, rel: &str) -> String {
    sb.path(rel).to_str().unwrap().to_string()
}

fn contents(sb: &Sandbox, rel: &str) -> String {
    std::fs::read_to_string(sb.path(rel)).unwrap_or_default()
}

/// 以 `mode` 執行一次 `-p`，模型第一次回 `call`；回傳第二次請求中的工具結果。
fn run(sb: &Sandbox, mode: &str, permissions: Value, extra: &[&str], call: Value) -> Outcome {
    sb.settings(json!({"permissions": permissions}));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call]), Reply::Json(vec![text("DONE")])]);
    let mut args = vec!["--permission-mode", mode, "--session-id", SESSION];
    args.extend_from_slice(extra);
    args.extend_from_slice(&["-p", "go"]);
    assert!(sb.print(port, &args, &[]), "ommd -p 應以 0 結束");
    let results = blocks(&stub.request(2)).into_iter().map(|(_, b)| b).filter(|b| b["type"] == "tool_result");
    let last = results.last().expect("第二次請求沒有工具結果");
    Outcome { text: last["content"].to_string(), is_error: last["is_error"] == json!(true) }
}

/// AC-203-01-c、e：Write 一律不執行，allow 不能略過；對照組 default＋allow 會建立檔案。
#[test]
fn d314_write_is_refused_in_plan_mode_even_with_allow() {
    for permissions in [json!({}), json!({"allow": ["Write"]})] {
        let sb = Sandbox::new();
        let out = run(&sb, "plan", permissions.clone(), &[], write(&path_of(&sb, "proj/a.txt")));
        assert!(!sb.ran("a.txt"), "{permissions}：檔案不得建立");
        assert!(out.is_error, "{permissions}：{}", out.text);
        assert!(out.text.contains("Cannot write to ") && out.text.contains("a.txt") && out.text.contains(PLAN_TEXT), "{}", out.text);
    }
    let sb = Sandbox::new();
    let out = run(&sb, "default", json!({"allow": ["Write"]}), &[], write(&path_of(&sb, "proj/a.txt")));
    assert!(!out.is_error, "對照組：{}", out.text);
    assert_eq!(contents(&sb, "proj/a.txt"), "new", "對照組應建立檔案");
}

/// AC-203-01-c、e：Edit 同上；檔案內容不變。
#[test]
fn d314_edit_is_refused_in_plan_mode_even_with_allow() {
    for permissions in [json!({}), json!({"allow": ["Edit"]})] {
        let sb = Sandbox::new();
        std::fs::write(sb.path("proj/e.txt"), "old").unwrap();
        let out = run(&sb, "plan", permissions.clone(), &[], edit(&path_of(&sb, "proj/e.txt")));
        assert_eq!(contents(&sb, "proj/e.txt"), "old", "{permissions}：內容不得改變");
        assert!(out.is_error && out.text.contains("Cannot write to ") && out.text.contains(PLAN_TEXT), "{permissions}：{}", out.text);
    }
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/e.txt"), "old").unwrap();
    let out = run(&sb, "default", json!({"allow": ["Edit"]}), &[], edit(&path_of(&sb, "proj/e.txt")));
    assert!(!out.is_error, "對照組：{}", out.text);
    assert_eq!(contents(&sb, "proj/e.txt"), "new", "對照組應修改檔案");
}

/// AC-203-01-f：`--permission-prompts auto` 不能讓 plan 模式的 Write 執行；對照組 default＋auto 會執行。
#[test]
fn d314_prompts_auto_does_not_write_in_plan_mode() {
    let auto = ["--permission-prompts", "auto"];
    let sb = Sandbox::new();
    let out = run(&sb, "plan", json!({}), &auto, write(&path_of(&sb, "proj/a.txt")));
    assert!(!sb.ran("a.txt"));
    assert!(out.is_error && out.text.contains(PLAN_TEXT), "{}", out.text);
    let sb = Sandbox::new();
    let out = run(&sb, "default", json!({}), &auto, write(&path_of(&sb, "proj/a.txt")));
    assert!(!out.is_error && sb.ran("a.txt"), "對照組應執行：{}", out.text);
}

/// AC-203-01-b：唯讀 Bash 直接執行並回傳輸出。
#[test]
fn d314_readonly_bash_runs_in_plan_mode() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/r.txt"), "D314-CONTENT").unwrap();
    let out = run(&sb, "plan", json!({}), &[], bash("t1", "cat r.txt"));
    assert!(!out.is_error && out.text.contains("D314-CONTENT"), "{}", out.text);
}

/// AC-203-01-d、f：非唯讀 Bash 依權限規則：allow 執行；沒有規則時 `-p` 拒絕，加 `--permission-prompts auto` 也拒絕。
#[test]
fn d314_non_readonly_bash_follows_the_rules_in_plan_mode() {
    for rule in ["Bash", "Bash(touch:*)"] {
        let sb = Sandbox::new();
        let out = run(&sb, "plan", json!({"allow": [rule]}), &[], bash("t1", "touch ran"));
        assert!(!out.is_error && sb.ran("ran"), "{rule} 應執行：{}", out.text);
    }
    let auto: &[&str] = &["--permission-prompts", "auto"];
    for extra in [&[][..], auto] {
        let sb = Sandbox::new();
        let out = run(&sb, "plan", json!({}), extra, bash("t1", "touch ran"));
        assert!(!sb.ran("ran"), "{extra:?} 不得執行");
        assert!(out.is_error, "{extra:?}：{}", out.text);
        assert!(!out.text.contains(PLAN_TEXT), "Bash 是一般的權限拒絕，不是 plan 專用訊息：{}", out.text);
    }
    let sb = Sandbox::new();
    let out = run(&sb, "default", json!({}), auto, bash("t1", "touch ran"));
    assert!(!out.is_error && sb.ran("ran"), "對照組 default＋auto 應執行：{}", out.text);
}

/// 判斷順序：命中 deny 時顯示 deny 的訊息，不是 plan 的訊息；Bash 的 deny 優先於 allow。
#[test]
fn d314_deny_rules_come_before_plan_mode() {
    let sb = Sandbox::new();
    let out = run(&sb, "plan", json!({"deny": ["Edit(a.txt)"]}), &[], write(&path_of(&sb, "proj/a.txt")));
    assert!(!sb.ran("a.txt") && out.is_error, "{}", out.text);
    assert!(out.text.contains("Edit(a.txt)") && !out.text.contains(PLAN_TEXT), "應列出 deny 規則：{}", out.text);
    let sb = Sandbox::new();
    let rules = json!({"allow": ["Bash"], "deny": ["Bash(touch:*)"]});
    let out = run(&sb, "plan", rules, &[], bash("t1", "touch ran"));
    assert!(!sb.ran("ran") && out.is_error, "{}", out.text);
}

/// AC-203-05：本會話的計畫檔可以寫入；同目錄的其他檔案、其他會話的計畫檔、指向外部的符號連結都不行。
#[test]
fn d314_only_the_own_plan_file_is_writable() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("plans")).unwrap();
    let rules = json!({"plansDirectory": path_of(&sb, "plans")});
    let own = format!("plans/{SESSION}-1.md");
    let out = run(&sb, "plan", rules.clone(), &[], write(&path_of(&sb, &own)));
    assert!(!out.is_error, "本會話的計畫檔應可寫入：{}", out.text);
    assert_eq!(contents(&sb, &own), "new");

    let other = "plans/d3140000-0000-4000-8000-000000000999-1.md".to_string();
    for rel in ["plans/notes.md".to_string(), other, format!("plans/{SESSION}-x.md")] {
        let out = run(&sb, "plan", rules.clone(), &[], write(&path_of(&sb, &rel)));
        assert!(out.is_error && out.text.contains(PLAN_TEXT), "{rel}：{}", out.text);
        assert!(!sb.path("").join(&rel).exists(), "{rel} 不得建立");
    }

    std::fs::write(sb.path("proj/victim.txt"), "old").unwrap();
    let link = format!("plans/{SESSION}-2.md");
    std::os::unix::fs::symlink(sb.path("proj/victim.txt"), sb.path("").join(&link)).unwrap();
    let out = run(&sb, "plan", rules, &[], write(sb.path("").join(&link).to_str().unwrap()));
    assert!(out.is_error, "符號連結不得寫入：{}", out.text);
    assert_eq!(contents(&sb, "proj/victim.txt"), "old", "連結的目標不得改變");
}

fn own_name(seq: u32) -> String {
    format!("plans/{SESSION}-{seq}.md")
}

/// SA-203：硬連結到專案檔的「計畫檔」不可寫；對照是同名慣例的一般檔照常寫入。
#[test]
fn d314_a_hard_linked_plan_file_is_refused() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("plans")).unwrap();
    let rules = json!({"plansDirectory": path_of(&sb, "plans")});
    std::fs::write(sb.path("proj/victim.txt"), "old").unwrap();
    std::fs::hard_link(sb.path("proj/victim.txt"), sb.path(&own_name(1))).unwrap();
    let out = run(&sb, "plan", rules.clone(), &[], write(&path_of(&sb, &own_name(1))));
    assert_eq!(contents(&sb, "proj/victim.txt"), "old", "{}", out.text);
    assert!(out.is_error, "{}", out.text);

    std::fs::write(sb.path(&own_name(2)), "old").unwrap();
    run(&sb, "plan", rules, &[], write(&path_of(&sb, &own_name(2))));
    assert_eq!(contents(&sb, &own_name(2)), "new");
}

/// SA-203：工作目錄內的計畫目錄是連到外面的符號連結時不可寫；對照是真正的目錄。
#[test]
fn d314_a_plans_directory_linked_outside_is_refused() {
    for linked in [true, false] {
        let sb = Sandbox::new();
        std::fs::create_dir_all(sb.path("outside")).unwrap();
        if linked {
            std::os::unix::fs::symlink(sb.path("outside"), sb.path("proj/plans")).unwrap();
        } else {
            std::fs::create_dir_all(sb.path("proj/plans")).unwrap();
        }
        let rel = format!("proj/{}", own_name(1));
        let out = run(&sb, "plan", json!({"plansDirectory": "plans"}), &[], write(&path_of(&sb, &rel)));
        assert_eq!(contents(&sb, &rel) == "new", !linked, "linked={linked}：{}", out.text);
    }
}

/// SA-203：檔名大小寫、`..` 與 deny 規則。每個「不寫」都有只差一點的「寫入」對照。
#[test]
fn d314_plan_file_names_and_rules() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("plans/x")).unwrap();
    let plans = path_of(&sb, "plans");
    let rules = json!({"plansDirectory": plans});
    let deny = json!({"plansDirectory": plans, "deny": [format!("Edit(/{plans}/**)")]});
    let upper = format!("{}-1.md", SESSION.to_uppercase());
    for (label, permissions, path, target, written) in [
        ("大小寫不同", &rules, format!("{plans}/{upper}"), format!("plans/{upper}"), false),
        ("經由計畫檔名跳到別的檔", &rules, format!("{plans}/{SESSION}-1.md/../other.md"), "plans/other.md".to_string(), false),
        ("deny", &deny, path_of(&sb, &own_name(1)), own_name(1), false),
        ("經由子目錄回到計畫檔", &rules, format!("{plans}/x/../{SESSION}-1.md"), own_name(1), true),
    ] {
        let out = run(&sb, "plan", permissions.clone(), &[], write(&path));
        assert_eq!(contents(&sb, &target) == "new", written, "{label}：{}", out.text);
    }
}
