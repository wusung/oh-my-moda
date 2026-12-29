//! D-273（安全）：設定來源無法使用或其中的選項不採用時要報錯或提示，不會悄悄略過限制。
//! `--settings` 本身在 `d268_settings_path.rs`。
#![cfg(unix)]

use crate::d114_support::{alive, Run, SLOW};
use crate::d235_support::*;
use crate::d248_support::*;
use std::process::Command;

const DENY: &str = r#"{"permissions":{"deny":["Bash"]}}"#;
const SETTINGS: [&str; 2] = ["OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE"];
const MANAGED: [&str; 2] = ["OMMD_MANAGED_SETTINGS_FILE", "OMD_MANAGED_SETTINGS_FILE"];

fn touch(bg: &Bg) -> Call {
    bash(&format!("touch '{}'", bg.str("ran")))
}

/// 在 `proj` 執行；腳本要求建立標記檔。
#[track_caller]
fn run(bg: &mut Bg, args: &[&str]) -> Run {
    let call = vec![touch(bg)];
    bg.script(call);
    bg.run_in("proj", args)
}

/// 沒有開始：結束碼 1，沒有請求、worktree 與背景工作紀錄。
#[track_caller]
fn assert_not_started(bg: &Bg, run: &Run, message: &str, case: &str) {
    assert_eq!(run.code, Some(1), "{case}：{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains(&format!("Error: {message}")), "{case}：{}", run.stderr);
    assert_eq!((bg.model_requests(), bg.added().len(), bg.records().len()), (0, 0, 0), "{case}");
    assert!(!bg.exists("ran"), "{case}");
}

/// 會話照常執行，但 Bash 被設定拒絕。
#[track_caller]
fn assert_denied(bg: &Bg, run: Run, case: &str) {
    assert_eq!(run.code, Some(0), "{case}：{}", run.stderr);
    let out = bg.results(run.stderr);
    assert_eq!(out.results.len(), 1, "{case}：{}", out.stderr);
    out.err(0);
    assert!(!bg.exists("ran"), "{case}：Bash 已執行");
}

// ---- (1) 環境變數指定的設定檔 ----

#[test]
fn settings_variable_must_name_a_usable_file() {
    let modes = [&["-p", "hi"][..], &[], &["--worktree", "foo", "-p", "hi"], &["--background", "--worktree", "foo", "hi"]];
    for name in SETTINGS {
        let mut bg = Bg::new();
        bg.write("proj/s.json", DENY);
        bg.repos.0.env(SETTINGS[0], ""); // 空字串視同沒有設定，改看舊名
        for (value, reason) in [("missing.json", "file not found: 'missing.json'"), (".git", "not a regular file: '.git'")] {
            bg.repos.0.env(name, value);
            for mode in modes {
                let out = run(&mut bg, mode);
                assert_not_started(&bg, &out, &format!("{name}: {reason}"), &format!("{name}={value} {mode:?}"));
            }
        }
        // 對照：檔案存在時照常執行，規則生效。
        bg.repos.0.env(name, "s.json");
        let out = run(&mut bg, &["-p", "hi"]);
        assert_denied(&bg, out, name);
    }
}

/// 不啟動會話的命令不受影響，可以用來建立該檔；`--settings` 會取代環境變數，因此不檢查。
#[test]
fn missing_settings_variable_does_not_affect_other_commands() {
    let mut bg = Bg::new();
    bg.write("proj/s.json", DENY);
    bg.repos.0.env(SETTINGS[0], "missing.json");
    let list = run(&mut bg, &["mcp", "list"]);
    assert_eq!(list.code, Some(0), "{}{}", list.stdout, list.stderr);
    let out = run(&mut bg, &["--settings", "s.json", "-p", "hi"]);
    assert_denied(&bg, out, "--settings");
    // 對照：啟動會話時會報錯。
    let out = run(&mut bg, &["-p", "hi"]);
    assert_not_started(&bg, &out, "OMMD_SETTINGS_FILE: file not found", "-p");
}

#[test]
fn failed_respawn_keeps_the_old_process() {
    let mut r = Repos::new();
    r.write("proj/s.json", DENY);
    r.0.env(SETTINGS[0], "s.json");
    let id = r.background(&["--worktree", "foo", SLOW]);
    let old = r.pid(&id);
    std::fs::remove_file(r.path("proj/s.json")).unwrap();
    let run = r.run(&["respawn", &id]);
    assert_eq!(run.code, Some(1), "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains("Error: OMMD_SETTINGS_FILE: file not found"), "{}", run.stderr);
    assert!(alive(old) && r.pid(&id) == old);
}

// ---- (2)、(5) `--config` ----

#[test]
fn config_names_the_options_it_ignores() {
    let mut bg = Bg::new();
    bg.write("proj/c.json", r#"{"max_tokens":1234,"permissions":{"deny":["Bash"]},"env":{"K":"sk-fake-d273"}}"#);
    let out = run(&mut bg, &["--config", "c.json", "-p", "hi"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    let warnings: Vec<&str> = out.stderr.lines().filter(|line| line.starts_with("warning: --config:")).collect();
    assert_eq!(warnings.len(), 1, "{}", out.stderr);
    assert!(["permissions", "env", "--settings"].iter().all(|text| warnings[0].contains(text)), "{warnings:?}");
    assert!(!out.stderr.contains("sk-fake-d273"), "{}", out.stderr);
    assert_eq!(bg.max_tokens(), [1234]);
}

#[test]
fn config_accepts_numbers_and_strings_for_max_tokens() {
    let mut bg = Bg::new();
    for (file, text) in [("n.json", r#"{"max_tokens":1234}"#), ("s.json", r#"{"max_tokens":"1234"}"#), ("y.yaml", "max_tokens: 1234\n")] {
        bg.write(&format!("proj/{file}"), text);
        let out = run(&mut bg, &["--config", file, "-p", "hi"]);
        assert_eq!((out.code, bg.max_tokens()), (Some(0), vec![1234]), "{file}：{}", out.stderr);
        assert!(!out.stderr.contains("--config"), "{file}：{}", out.stderr);
    }
}

#[test]
fn config_rejects_unusable_values() {
    let mut bg = Bg::new();
    let cases = [
        (r#"{"max_tokens":0}"#, "--config: invalid value for 'max_tokens'"),
        (r#"{"max_tokens":-1}"#, "--config: invalid value for 'max_tokens'"),
        (r#"{"max_tokens":1.5}"#, "--config: invalid value for 'max_tokens'"),
        (r#"{"max_tokens":4294967296}"#, "--config: invalid value for 'max_tokens'"),
        (r#"{"max_tokens":"many"}"#, "--config: invalid value for 'max_tokens'"),
        (r#"{"model":5}"#, "--config: invalid value for 'model'"),
        (r#"{"model":" "}"#, "--config: invalid value for 'model'"),
        (r#"["model"]"#, "invalid config file"),
        ("{", "invalid config file"),
    ];
    for (text, message) in cases {
        bg.write("proj/c.json", text);
        let out = run(&mut bg, &["--config", "c.json", "--worktree", "foo", "-p", "hi"]);
        assert_not_started(&bg, &out, message, text);
    }
    // 對照：沒有值的鍵與空檔視同沒有設定。
    for text in [r#"{"model":null,"max_tokens":null}"#, ""] {
        bg.write("proj/c.json", text);
        let out = run(&mut bg, &["--config", "c.json", "-p", "hi"]);
        assert_eq!((out.code, bg.model_requests() > 0), (Some(0), true), "{text:?}：{}", out.stderr);
    }
}

// ---- (3) managed 設定檔 ----

#[test]
fn relative_managed_settings_use_the_launch_directory() {
    for name in MANAGED {
        let mut bg = Bg::new();
        bg.write("proj/m.json", r#"{"permissions":{"deny":["Bash(touch *)"]}}"#);
        bg.repos.0.env(MANAGED[0], "");
        bg.repos.0.env(name, "m.json");
        for args in [&["-p", "hi"][..], &["--worktree", "foo", "-p", "hi"]] {
            let calls = vec![touch(&bg), bash("echo allowed")];
            bg.script(calls);
            let run = bg.run_in("proj", args);
            assert_eq!(run.code, Some(0), "{name} {args:?}：{}", run.stderr);
            let out = bg.results(run.stderr);
            out.err(0);
            assert!(out.ok(1).contains("allowed"), "{name} {args:?}：找不到設定檔時所有呼叫都會被拒");
            assert!(!bg.exists("ran"), "{name} {args:?}");
        }
    }
}

// ---- (4) `--settings <(命令)` ----

#[test]
fn process_substitution_is_reported_as_not_a_regular_file() {
    let bg = Bg::new();
    let ommd = bg.command(&[]);
    let out = Command::new("bash")
        .args(["-c", r#"exec "$0" --settings <(echo '{}') -p hi"#, env!("CARGO_BIN_EXE_ommd")])
        .env_clear()
        .envs(ommd.get_envs().filter_map(|(key, value)| Some((key, value?))))
        .current_dir(ommd.get_current_dir().unwrap())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!((out.status.code(), bg.model_requests()), (Some(1), 0), "{stderr}");
    assert!(stderr.contains("Error: --settings: not a regular file: '/dev/fd/"), "{stderr}");
}
