//! SA-069（REQ-069 AC-069-05、FR-069-06、AC-069-19）：`ommd purge <path>` 查無資料時以結束碼 1 結束。
//!
//! 執行中背景工作時維持現行行為（exit 0），`--all` 全無資料也維持 0，兩者不在此檔覆蓋。
//!
//! 每個「查無資料 → exit 1」案例都只差一個條件的對照測為 exit 0。
//! 只經 `Sandbox::command`：環境清空、HOME 與資料目錄都在暫存目錄，`snapshot()` 前後相等即證明檔案不變。
#![cfg(unix)]

use crate::sa344_support::{shown, Sandbox};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::Path;

/// 路徑編碼規則與 `purge.rs::project_key_for` 一致。
fn project_key_for(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// `No ommd project data found for <絕對路徑> under <HOME>/.claude.`
fn nothing_message(abs: &str, home: &str) -> String {
    format!("No ommd project data found for {abs} under {home}/.claude.")
}

/// 讀取 `home/.claude.json` 的狀態（`sb.state()` 讀的是 `home/.ommd.json`，兩者不同檔案）。
fn claude_json_state(sb: &Sandbox) -> Value {
    serde_json::from_slice(&fs::read(sb.path("home/.claude.json")).unwrap()).unwrap()
}

/// 查無資料：結束碼 1、stderr 印完整訊息、stdout 為空、snapshot 前後完全不變（沒有刪除任何檔案）。
fn assert_no_data(sb: &Sandbox, args: &[&str], abs: &str) {
    let home = sb.text("home");
    let before = sb.snapshot();
    let full_args: Vec<&str> = std::iter::once(abs).chain(args.iter().copied()).collect();
    let out = sb.run(&full_args);
    let code = out.status.code();
    assert_eq!(
        code,
        Some(1),
        "EXIT CODE for {full_args:?}; stdout={:?}; stderr={:?}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains(&format!("No ommd project data found for {abs} under {home}/.claude.")),
        "{full_args:?}: stderr={stderr}"
    );
    assert!(
        out.stdout.is_empty(),
        "{full_args:?}: stdout 應為空，實際={:?}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert_eq!(sb.snapshot(), before, "{full_args:?} 改動了檔案");
}

/// 專案目錄已刪除但 `~/.claude.json` 仍有條目：照舊清除條目與資料，結束碼 0（AC-069-19）。
#[test]
fn deleted_dir_entry_still_cleared() {
    let sb = Sandbox::new();
    let gone = sb.text("work/gone");
    let gone2 = sb.text("work/gone-2");
    fs::create_dir_all(sb.path("work/gone")).unwrap();
    fs::create_dir_all(sb.path("work/gone-2")).unwrap();

    let mut projects = Map::new();
    for p in [gone.as_str(), gone2.as_str()] {
        let base = sb.path(&format!("home/.claude/projects/{}", project_key_for(Path::new(p))));
        fs::create_dir_all(base.join("transcripts")).unwrap();
        projects.insert(p.to_string(), json!({}));
    }
    sb.write("home/.claude.json", &json!({"projects": projects}).to_string());

    // 對照：目錄存在、有資料 → 資料目錄與 ~/.claude.json 條目皆刪除，exit 0
    //（資料目錄 1 個 + ~/.claude.json 條目 1 個＝2 個 item）。
    let out = sb.purge(&[gone.as_str(), "-y"]);
    assert!(out.contains("2/2 item(s) deleted"), "{out}");
    assert!(!sb
        .path(&format!(
            "home/.claude/projects/{}/transcripts",
            project_key_for(Path::new(gone.as_str()))
        ))
        .exists());
    let state: Value = claude_json_state(&sb);
    assert!(!state["projects"].as_object().unwrap().contains_key(gone.as_str()), "{state}");
    assert!(state["projects"].as_object().unwrap().contains_key(gone2.as_str()), "{state}");

    // 目錄刪掉後，purge 別的鍵上的資料仍須成功並清除那個條目。
    //（home/.claude/projects/<key>/transcripts 資料目錄 + ~/.claude.json 條目＝2 個 item）。
    fs::remove_dir_all(sb.path("work/gone-2")).unwrap();
    let out = sb.purge(&[gone2.as_str(), "-y"]);
    assert!(out.contains("2/2 item(s) deleted"), "{out}");
    assert!(!sb
        .path(&format!(
            "home/.claude/projects/{}/transcripts",
            project_key_for(Path::new(gone2.as_str()))
        ))
        .exists());
    let state: Value = claude_json_state(&sb);
    assert!(!state["projects"].as_object().unwrap().contains_key(gone2.as_str()), "{state}");
}

/// 路徑不存在（AC-069-05）：與「存在但無資料」同一則訊息，結束碼 1，檔案不變。
#[test]
fn nonexistent_path_exits_one() {
    let sb = Sandbox::new();
    let missing = sb.text("work/does-not-exist");
    assert_no_data(&sb, &["-y"], missing.as_str());
}

/// 已存在但沒有任何 project data，無背景工作：`-y`、`--dry-run`、`-i` 皆以 1 結束、檔案不變。
#[test]
fn exists_but_no_data_exits_one() {
    let sb = Sandbox::new();
    let app = sb.text("work/app"); // Sandbox::new 已建立這個空目錄，卻沒有任何 project data
    for args in [&["-y"] as &[&str], &["--dry-run"], &["-i"]] {
        assert_no_data(&sb, args, app.as_str());
    }
}

/// 會話紀錄無 `cwd`（無法判定歸屬）：保留，結束碼 1（SA-069）。
#[test]
fn session_without_cwd_exits_one() {
    let sb = Sandbox::new();
    let app = sb.text("work/app");
    fs::create_dir_all(sb.path("work/app")).unwrap();
    let id = "00000001-0000-4000-8000-000000000000";
    sb.write(
        &format!("home/.moda/sessions/{id}.json"),
        &json!({"id": id}).to_string(), // 無 cwd
    );
    sb.write(&format!("home/.moda/sessions/{id}.messages.jsonl"), "{}\n");

    let before = sb.snapshot();
    let out = sb.run(&[app.as_str(), "-y"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let text = shown(&out);
    assert!(
        text.contains(&format!(
            "No ommd project data found for {app} under {}",
            sb.text("home")
        )),
        "{text}"
    );
    assert_eq!(sb.snapshot(), before);
}

/// 對照：會話紀錄有 `cwd` → 屬於該專案，可刪除，結束碼 0。
#[test]
fn session_with_cwd_deleted_exit_zero() {
    let sb = Sandbox::new();
    let app = sb.text("work/app");
    fs::create_dir_all(sb.path("work/app")).unwrap();
    let id = "00000001-0000-4000-8000-000000000000";
    sb.write(
        &format!("home/.moda/sessions/{id}.json"),
        &json!({"id": id, "cwd": app}).to_string(),
    );
    sb.write(&format!("home/.moda/sessions/{id}.messages.jsonl"), "{}\n");

    let out = sb.purge(&[app.as_str(), "-y"]);
    assert!(out.contains("1/1 item(s) deleted"), "{out}");
    assert!(!sb.path(&format!("home/.moda/sessions/{id}.json")).exists());
}

/// 有執行中的背景工作紀錄（無 pid，視為剛啟動）：保留，結束碼 0（維持現行行為）。
#[test]
fn running_background_session_keeps_exit_zero() {
    let sb = Sandbox::new();
    let app = sb.text("work/app");
    fs::create_dir_all(sb.path("work/app")).unwrap();
    fs::create_dir_all(sb.path("home/.moda/background-sessions")).unwrap();
    let id = "00000001-0000-4000-8000-000000000000";
    sb.write(
        &format!("home/.moda/background-sessions/{id}.json"),
        &json!({
            "id": id,
            "short_id": "00000001",
            "name": null,
            "status": "running",
            "created_unix": 1,
            "cwd": app,
            "agent_type": "default",
            "argv": []
        })
        .to_string(),
    );

    let out = sb.purge(&[app.as_str(), "-y"]);
    assert!(out.contains("00000001"), "{out}");
    assert!(sb.path(&format!("home/.moda/background-sessions/{id}.json")).exists());
}
