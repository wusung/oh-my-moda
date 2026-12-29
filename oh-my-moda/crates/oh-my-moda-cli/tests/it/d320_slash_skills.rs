//! D-320：互動模式以 `/<名稱>` 執行 `.claude/skills` 的技能與 `.claude/commands` 的命令。

use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;

const BODY: &str = "SKILL-BODY";

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn skill(sb: &Sandbox, dir: &str, extra: &str, body: &str) {
    write(&sb.path(dir).join("SKILL.md"), &format!("---\ndescription: d\n{extra}---\n{body}"));
}

/// 啟動互動模式並送出一行輸入。
fn enter(sb: &Sandbox, args: &[&str], input: &str) -> (Arc<Stub>, Tui) {
    let (stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(sb, port, BAR, args);
    tui.send(&format!("{input}\r"));
    (stub, tui)
}

/// 請求中最後一則使用者訊息。
fn last_user(request: &Value) -> String {
    let messages = request["messages"].as_array().unwrap();
    messages.iter().rev().find(|m| m["role"] == "user").unwrap()["content"].to_string()
}

/// 再送出一則一般訊息，確認先前的輸入沒有把技能內文送給模型。
fn assert_not_sent(stub: &Stub, tui: &mut Tui, case: &str) {
    tui.send("plain-question\r");
    for n in 1.. {
        let request = stub.request(n);
        assert!(!request["messages"].to_string().contains(BODY), "{case}：{request}");
        if last_user(&request).contains("plain-question") {
            return;
        }
    }
}

#[test]
fn skills_and_commands_from_every_place_are_sent_with_their_arguments() {
    let place = |file: &str, front: &str| (file.to_string(), front.to_string());
    for (case, (file, front), input) in [
        ("使用者技能", place("home/.claude/skills/note-it/SKILL.md", ""), "/note-it"),
        ("專案技能", place("proj/.claude/skills/note-it/SKILL.md", ""), "/note-it"),
        ("frontmatter 名稱", place("proj/.claude/skills/note-it/SKILL.md", "name: other\n"), "/other"),
        ("使用者命令", place("home/.claude/commands/note-it.md", ""), "/note-it"),
        ("專案子目錄命令", place("proj/.claude/commands/sub/note-it.md", ""), "/sub:note-it"),
    ] {
        let sb = Sandbox::new();
        write(&sb.path(&file), &format!("---\ndescription: d\n{front}---\n{BODY} [$ARGUMENTS]"));
        let (stub, tui) = enter(&sb, &[], &format!("{input} two  words"));
        let sent = last_user(&stub.request(1));
        assert!(sent.contains(&format!("{BODY} [two  words]")), "{case}：{sent}");
        assert_eq!(tui.count("Unknown command"), 0, "{case}");
    }
}

/// 與 `Skill` 工具相同：使用者技能優先於專案技能與 `skills.paths`。
#[test]
fn the_user_skill_wins_over_others_with_the_same_name() {
    let sb = Sandbox::new();
    skill(&sb, "home/.claude/skills/note-it", "", "FROM-USER");
    skill(&sb, "proj/.claude/skills/note-it", "", "FROM-PROJECT");
    skill(&sb, "home/more/note-it", "", "FROM-PATHS");
    sb.settings(json!({"skills": {"paths": [sb.path("home/more")]}}));
    let (stub, _tui) = enter(&sb, &[], "/note-it now");
    let sent = last_user(&stub.request(1));
    assert!(sent.contains("FROM-USER") && !sent.contains("FROM-P"), "{sent}");
}

#[test]
fn a_skill_reserved_for_the_model_is_explained_and_not_sent() {
    let sb = Sandbox::new();
    skill(&sb, "proj/.claude/skills/note-it", "user-invocable: false\n", BODY);
    let (stub, mut tui) = enter(&sb, &[], "/note-it now");
    tui.wait_count("This skill can only be invoked by Claude, not directly by users.", 1);
    assert_not_sent(&stub, &mut tui, "user-invocable: false");
}

/// `disable-model-invocation` 只限制模型；使用者仍可執行。`off` 則兩者都不行。
#[test]
fn settings_decide_who_can_run_a_skill() {
    let sb = Sandbox::new();
    skill(&sb, "proj/.claude/skills/note-it", "disable-model-invocation: true\n", BODY);
    let (stub, _tui) = enter(&sb, &[], "/note-it now");
    assert!(last_user(&stub.request(1)).contains(BODY));

    for (value, runs) in [("user-invocable-only", true), ("off", false)] {
        let sb = Sandbox::new();
        skill(&sb, "proj/.claude/skills/note-it", "", BODY);
        sb.settings(json!({"skillOverrides": {"note-it": value}}));
        let (stub, mut tui) = enter(&sb, &[], "/note-it now");
        if runs {
            assert!(last_user(&stub.request(1)).contains(BODY), "{value}");
        } else {
            tui.wait_count("Unknown command", 1);
            assert_not_sent(&stub, &mut tui, value);
        }
    }
}

/// 停用自訂內容的旗標；對照組是第一個測試（不帶旗標時會送出）。
/// 互動模式目前加上 `--disable-slash-commands` 就不啟動（SA-027），所以不列。
#[test]
fn modes_without_custom_content_do_not_run_them() {
    for flag in ["--bare", "--safe-mode"] {
        let sb = Sandbox::new();
        skill(&sb, "home/.claude/skills/note-it", "", BODY);
        skill(&sb, "proj/.claude/skills/note-it", "", BODY);
        let (stub, mut tui) = enter(&sb, &[flag], "/note-it now");
        assert_not_sent(&stub, &mut tui, flag);
    }
}

/// `.claude/skills` 內的腳本不執行；`skills.paths` 的腳本照舊執行。
#[test]
fn only_scripts_from_configured_paths_run() {
    for (dir, runs) in [("proj/.claude/skills/note-it", false), ("home/more/note-it", true)] {
        let sb = Sandbox::new();
        skill(&sb, dir, "", BODY);
        let marker = sb.path("proj/ran");
        write(&sb.path(dir).join("run.sh"), &format!("#!/bin/sh\ntouch '{}'\necho SCRIPT-OUTPUT\n", marker.display()));
        sb.settings(json!({"skills": {"paths": [sb.path("home/more")]}}));
        let (stub, _tui) = enter(&sb, &[], "/note-it now");
        let sent = last_user(&stub.request(1));
        assert_eq!((sb.ran("ran"), sent.contains("SCRIPT-OUTPUT"), sent.contains(BODY)), (runs, runs, !runs), "{dir}：{sent}");
    }
}
