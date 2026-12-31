//! SA-182 第 2 批（REQ-182 FR-182-10）：`claudeMdExcludes` 與 `--add-dir` 目錄的指示檔。以送給模型的請求判斷。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{json, Value};
use std::os::unix::fs::symlink;

const ENV: (&str, &str) = ("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "1");
const RULE: &str = "proj/.claude/rules/p.md";

fn write(sb: &Sandbox, rel: &str, text: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn sandbox(files: &[(&str, &str)]) -> Sandbox {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
    for (rel, text) in files {
        write(&sb, rel, text);
    }
    sb
}

fn excludes(sb: &Sandbox, rel: &str) -> Value {
    json!({"claudeMdExcludes": [sb.path(rel)]})
}

/// 執行 `ommd -p`；`reads` 不為空時模型先讀取這些檔案。回傳最後一次請求與 stderr。
#[track_caller]
fn run(sb: &Sandbox, reads: &[&str], args: &[&str], envs: &[(&str, &str)]) -> (String, String) {
    let calls: Vec<Value> = reads.iter().enumerate().map(|(i, path)| json!({"type": "tool_use", "id": format!("t{i}"), "name": "read", "input": {"path": path}})).collect();
    let replies = if calls.is_empty() { vec![] } else { vec![Reply::Json(calls)] };
    let last = replies.len() + 1;
    let (stub, port) = Stub::start(replies);
    let mut command = sb.command(port, &[&["-p", "go", "--permission-mode", "bypassPermissions"], args].concat());
    let out = command.envs(envs.iter().copied()).stdin(std::process::Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{args:?}: {stderr}");
    assert_eq!(stub.received(), last, "{args:?}: {stderr}");
    (stub.request(last).to_string(), stderr)
}

/// `texts` 各出現幾次。
#[track_caller]
fn assert_counts<const N: usize>(sent: &str, texts: [&str; N], expected: [usize; N], what: &str) {
    assert_eq!(texts.map(|text| sent.matches(text).count()), expected, "{what} {texts:?}");
}

#[test]
fn sa182_excludes_apply_from_every_settings_layer() {
    let cases = [
        (None, 1),
        (Some("home/.ommd/settings.json"), 0),
        (Some("proj/.claude/settings.json"), 0),
        (Some("proj/.claude/settings.local.json"), 0),
        (Some("managed.json"), 0),
        (Some("custom.json"), 0),
    ];
    for (file, expected) in cases {
        let sb = sandbox(&[(RULE, "PROJ-RULE"), ("home/.claude/rules/u.md", "USER-RULE")]);
        if let Some(file) = file {
            write(&sb, file, &excludes(&sb, RULE).to_string());
        }
        let custom = sb.path("custom.json");
        let args = ["--settings", custom.to_str().unwrap()];
        let (sent, stderr) = run(&sb, &[], if file == Some("custom.json") { &args } else { &[] }, &[]);
        assert_counts(&sent, ["PROJ-RULE", "USER-RULE"], [expected, 1], &format!("{file:?}"));
        assert!(!stderr.contains("rule"), "{file:?}: {stderr}");
    }
}

/// 讀不到的檔案會警告；排除之後連警告也沒有。
#[test]
fn sa182_excluded_files_are_not_read() {
    for (listed, warnings) in [(false, 1), (true, 0)] {
        let sb = sandbox(&[]);
        std::fs::create_dir_all(sb.path("proj/.claude/rules")).unwrap();
        std::fs::write(sb.path(RULE), [0xff, 0xfe]).unwrap();
        if listed {
            sb.settings(excludes(&sb, RULE));
        }
        let (_, stderr) = run(&sb, &[], &[], &[]);
        assert_eq!(stderr.matches("cannot read rule file").count(), warnings, "{stderr}");
    }
}

/// 專案內的連結：以連結路徑或目標路徑都能排除。
#[test]
fn sa182_excludes_match_the_link_or_its_target() {
    for (listed, expected) in [(None, 1), (Some("proj/.claude/rules/link.md"), 0), (Some("proj/shared/r.md"), 0)] {
        let sb = sandbox(&[(RULE, "PROJ-RULE"), ("proj/shared/r.md", "LINKED-RULE")]);
        symlink(sb.path("proj/shared/r.md"), sb.path("proj/.claude/rules/link.md")).unwrap();
        if let Some(listed) = listed {
            sb.settings(excludes(&sb, listed));
        }
        let (sent, _) = run(&sb, &[], &[], &[]);
        assert_counts(&sent, ["LINKED-RULE", "PROJ-RULE"], [expected, 1], &format!("{listed:?}"));
    }
}

#[test]
fn sa182_excluding_an_instruction_file_drops_its_imports() {
    for (listed, expected) in [(false, 1), (true, 0)] {
        let sb = sandbox(&[("proj/AGENTS.md", "PROJ-AGENTS @inc.md"), ("proj/inc.md", "PROJ-IMPORT"), ("home/.claude/AGENTS.md", "USER-AGENTS")]);
        if listed {
            sb.settings(excludes(&sb, "proj/AGENTS.md"));
        }
        let (sent, _) = run(&sb, &[], &[], &[]);
        assert_counts(&sent, ["PROJ-AGENTS", "PROJ-IMPORT", "USER-AGENTS"], [expected, expected, 1], &format!("{listed}"));
    }
}

/// 型別錯誤的項目略過，其他項目與其他設定照常。
#[test]
fn sa182_invalid_excludes_are_skipped() {
    for (valid, expected) in [(false, 1), (true, 0)] {
        let sb = sandbox(&[(RULE, "PROJ-RULE")]);
        let list = if valid { json!([5, sb.path(RULE)]) } else { json!(5) };
        sb.settings(json!({"claudeMdExcludes": list, "env": {"SA182_SEEN": "yes"}, "permissions": {"deny": ["Read"]}}));
        let (sent, _) = run(&sb, &[], &[], &[]);
        assert_counts(&sent, ["PROJ-RULE", "\"name\":\"read\"", "\"name\":\"write\""], [expected, 0, 1], &format!("{valid}"));
    }
}

const ADDED: [(&str, &str); 6] = [
    ("extra/CLAUDE.md", "DIR-MAIN"),
    ("extra/CLAUDE.local.md", "DIR-LOCAL"),
    ("extra/.claude/rules/plain.md", "DIR-RULE"),
    ("extra/.claude/rules/scoped.md", "---\npaths: [\"*.txt\"]\n---\nDIR-SCOPED"),
    ("extra/x.txt", "x"),
    ("proj/AGENTS.md", "PROJ-AGENTS"),
];

/// AC-182-14：帶 `paths` 的規則不載入，讀到符合的檔案也一樣。
#[test]
fn sa182_added_directories_load_only_with_the_variable() {
    let sb = sandbox(&ADDED);
    let (extra, file) = (sb.path("extra"), sb.path("extra/x.txt"));
    let args = ["--add-dir", extra.to_str().unwrap()];
    let texts = ["PROJ-AGENTS", "DIR-MAIN", "DIR-LOCAL", "DIR-RULE", "DIR-SCOPED"];
    let ommd = ("OMMD_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "1");
    let off = ("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "0");
    for (envs, expected) in [(&[ENV][..], [1, 1, 1, 1, 0]), (&[ommd], [1, 1, 1, 1, 0]), (&[off], [1, 0, 0, 0, 0]), (&[], [1, 0, 0, 0, 0])] {
        let (sent, _) = run(&sb, &[file.to_str().unwrap()], &args, envs);
        assert_counts(&sent, texts, expected, &format!("{envs:?}"));
    }
    let (sent, _) = run(&sb, &[], &args, &[ENV]);
    let order: Vec<usize> = texts[..4].iter().map(|text| sent.find(text).unwrap()).collect();
    assert!(order.is_sorted(), "{order:?}");
}

#[test]
fn sa182_added_directories_follow_excludes_and_safe_mode() {
    let sb = sandbox(&ADDED);
    let extra = sb.path("extra");
    let args = ["--add-dir", extra.to_str().unwrap()];
    let texts = ["DIR-MAIN", "DIR-LOCAL", "DIR-RULE"];
    let (sent, _) = run(&sb, &[], &[&args[..], &["--safe-mode"]].concat(), &[ENV]);
    assert_counts(&sent, texts, [0, 0, 0], "safe mode");
    sb.settings(excludes(&sb, "extra/.claude/rules/**"));
    let (sent, _) = run(&sb, &[], &args, &[ENV]);
    assert_counts(&sent, texts, [1, 1, 0], "排除規則");
    sb.settings(excludes(&sb, "extra/CLAUDE.md"));
    let (sent, _) = run(&sb, &[], &args, &[ENV]);
    assert_counts(&sent, texts, [0, 1, 1], "排除指示檔");
}

/// 連結不得離開加入的目錄；循環的連結會停止；專案本身的檔案不重複載入。
#[test]
fn sa182_added_rules_stay_inside_the_directory() {
    let sb = sandbox(&ADDED);
    write(&sb, "out/x.md", "OUTSIDE-RULE");
    let rules = sb.path("extra/.claude/rules");
    symlink(sb.path("out/x.md"), rules.join("out.md")).unwrap();
    symlink(&rules, rules.join("loop")).unwrap();
    let (extra, proj) = (sb.path("extra"), sb.path("proj"));
    let (sent, _) = run(&sb, &[], &["--add-dir", extra.to_str().unwrap(), proj.to_str().unwrap()], &[ENV]);
    assert_counts(&sent, ["DIR-RULE", "OUTSIDE-RULE", "PROJ-AGENTS"], [1, 0, 1], "連結");
}

/// `--bare` 只載入四個指示檔，與變數無關。
#[test]
fn sa182_bare_mode_is_unchanged() {
    let sb = sandbox(&ADDED);
    let extra = sb.path("extra");
    let instructions = |envs: &[(&str, &str)]| {
        let (sent, _) = run(&sb, &[], &["--bare", "--add-dir", extra.to_str().unwrap()], envs);
        assert_counts(&sent, ["DIR-MAIN", "DIR-LOCAL", "DIR-RULE", "PROJ-AGENTS"], [1, 0, 0, 0], &format!("{envs:?}"));
        let end = "<!-- /add-dir CLAUDE.md -->";
        sent[sent.find("<!-- add-dir").unwrap()..sent.rfind(end).unwrap() + end.len()].to_string()
    };
    assert_eq!(instructions(&[ENV]), instructions(&[]));
}
