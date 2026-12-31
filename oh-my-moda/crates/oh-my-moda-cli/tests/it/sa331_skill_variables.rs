//! SA-331 第 1 批（REQ-302 FR-302-08、09；AC-302-10 的 S15～S18）：技能內文的具名參數與變數。
//! 以送給模型的請求判斷：`Skill` 工具（`-p`、子代理）與互動模式的 `/<名稱>`。
#![cfg(unix)]

use crate::d217_support::stub::Stub;
use crate::d217_support::{BAR, Sandbox, Tui};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const VARIABLES: &str = "D=${CLAUDE_SKILL_DIR}; P=${CLAUDE_PROJECT_DIR}; S=${CLAUDE_SESSION_ID}; H=$HOME ${HOME} ${CLAUDE_PLUGIN_ROOT};";

fn write(path: &Path, text: &str) -> PathBuf {
    let dir = path.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(path, text).unwrap();
    dir.canonicalize().unwrap()
}

/// 使用者技能 `sk`，回傳它的目錄。
fn skill(sb: &Sandbox, front: &str, body: &str) -> PathBuf {
    write(&sb.path("home/.claude/skills/sk/SKILL.md"), &format!("---\ndescription: d\n{front}---\n{body}"))
}

/// 互動模式輸入 `input`，回傳送給模型的最後一則使用者訊息。
fn sent(sb: &Sandbox, args: &[&str], input: &str) -> String {
    let (stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(sb, port, BAR, args);
    tui.send(&format!("{input}\r"));
    let request: Value = stub.request(1);
    let messages = request["messages"].as_array().unwrap();
    let last = messages.iter().rev().find(|m| m["role"] == "user").unwrap();
    match &last["content"] {
        Value::String(text) => text.clone(),
        blocks => blocks.as_array().unwrap().iter().filter_map(|b| b["text"].as_str()).collect(),
    }
}

/// S16～S18：具名參數依序對應；沒有對應參數的占位符保留原文。
#[test]
fn sa331_named_and_numbered_arguments() {
    let cases = [
        ("arguments: [issue, branch]\n", "I=$issue B=$branch;", "/sk 12 dev", "I=12 B=dev;"),
        ("arguments: issue branch\n", "I=$issue B=$branch;", "/sk 12", "I=12 B=$branch;"),
        ("", "I=$issue $0 $1 $2 [$ARGUMENTS];", "/sk \"hello world\" second", "I=$issue hello world second $2 [\"hello world\" second];"),
        ("arguments: [issue]\n", "[$ARGUMENTS] $0 $issue;", "/sk", "[] $0 $issue;"),
        ("arguments: [issue]\n", "I=$issue;", "/sk ${CLAUDE_SKILL_DIR}", "I=${CLAUDE_SKILL_DIR};"),
    ];
    for (front, body, input, want) in cases {
        let sb = Sandbox::new();
        skill(&sb, front, body);
        let text = sent(&sb, &[], input);
        assert!(text.contains(want), "{input}：{text}");
        assert!(!text.contains("ARGUMENTS: "), "已使用的參數不再附加：{text}");
    }
}

/// S15：技能目錄、專案目錄、會話 ID；其他名稱保留原文。只用到變數時，參數仍附在最後。
#[test]
fn sa331_variables_are_filled_in() {
    let sb = Sandbox::new();
    let dir = skill(&sb, "", VARIABLES);
    let id = "0b9f5a52-6a0f-4a53-9d5e-3f1f5a6f0331";
    let text = sent(&sb, &["--session-id", id], "/sk extra");
    let project = sb.path("proj").canonicalize().unwrap();
    let want = format!("D={}; P={}; S={id}; H=$HOME ${{HOME}} ${{CLAUDE_PLUGIN_ROOT}};", dir.display(), project.display());
    assert!(text.contains(&want), "要有 {want}：{text}");
    assert!(text.contains("\n\nARGUMENTS: extra"), "{text}");
}

/// 外掛技能另有外掛根目錄與資料目錄。
#[test]
fn sa331_plugin_skills_get_the_plugin_directories() {
    let sb = Sandbox::new();
    let root = sb.path("plug");
    write(&root.join("skills/sk/SKILL.md"), "---\ndescription: d\n---\nR=${CLAUDE_PLUGIN_ROOT}; A=${CLAUDE_PLUGIN_DATA}; D=${CLAUDE_SKILL_DIR};");
    write(&root.join(".claude-plugin/plugin.json"), &json!({"name": "plug"}).to_string());
    let root = root.canonicalize().unwrap();
    let text = sent(&sb, &["--plugin-dir", root.to_str().unwrap()], "/plug:sk");
    let want = format!("R={0}; A=", root.display());
    assert!(text.contains(&want), "要有 {want}：{text}");
    assert!(text.contains("/.ommd/plugins/data/plug-inline; "), "{text}");
    assert!(text.contains(&format!("D={}/skills/sk;", root.display())), "{text}");
}
