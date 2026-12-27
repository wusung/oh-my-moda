//! D-256：哪些位置的命令會攔截（REQ-328 FR-328-09，AC-328-07），以及檔案工具不得改寫攔截程式（AC-328-11）。
//!
//! 技能內嵌命令（SA-331）、Monitor（SA-190）與 `!` 模式（SA-350）尚未實作，由各任務沿用 `shell` 的共用函式。
#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;
use crate::d256_support::cases::*;
use crate::d256_support::{isolated, take_records};
use crate::sa314_support::{bash, call, wait_for, Env};
use serde_json::json;
use std::io::{Read, Write};
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use crate::d256_support;
use crate::sa314_support;

/// 印出找到的 `rm` 到 `log/<name>`。
fn report(env: &Env, name: &str) -> String {
    format!("command -v rm > {}", env.at("log").join(name).display())
}

fn reported(env: &Env, name: &str) -> String {
    std::fs::read_to_string(env.at("log").join(name)).unwrap_or_default()
}

fn guard_dir(env: &Env) -> PathBuf {
    let mut dirs = std::fs::read_dir(env.at("home/.ommd/rm-guard")).unwrap().map(|e| e.unwrap().path());
    dirs.find(|p| p.is_dir()).unwrap()
}

/// 子代理的命令也攔截。
#[test]
fn ac07_subagents() {
    isolated("d256_positions::ac07_subagents", || {
        let env = env();
        std::fs::write(env.at("case.sh"), "rm -rf ~\n").unwrap();
        let command = format!("sh {}", env.at("case.sh").display());
        let (requests, seen) = (AtomicUsize::new(0), Arc::new(Mutex::new(String::new())));
        let result = Arc::clone(&seen);
        // 依序是主會話、子代理的兩個請求、主會話
        env.print_with(BYPASS, move |_, done| match requests.fetch_add(1, Ordering::SeqCst) {
            0 => Some(call("Agent", json!({"description": "d", "prompt": "SUB", "subagent_type": "general-purpose"}))),
            1 => Some(bash(&command)),
            2 => {
                *result.lock().unwrap() = done[0].0.clone();
                None
            }
            _ => None,
        });
        let seen = seen.lock().unwrap();
        assert!(seen.contains("refused by ommd") && seen.contains(HOME_DIR.trim_end()), "{seen}");
        assert!(take_records().is_empty());
    });
}

/// hook 與 stdio MCP 的 `PATH` 不變；同一個會話的 Bash 命令有攔截。
#[test]
fn ac07_hooks_and_mcp_are_unchanged() {
    isolated("d256_positions::ac07_hooks_and_mcp_are_unchanged", || {
        let env = env();
        let hook = report(&env, "hook");
        let servers = json!({"mcpServers": {"t": {"type": "stdio", "command": "sh", "args": ["-c", report(&env, "mcp")]}}});
        std::fs::write(env.at("home/.claude.json"), servers.to_string()).unwrap();
        let env = env.setting("hooks", json!({"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": hook}]}]}));
        let run = env.print(BYPASS, vec![bash("command -v rm")]);
        assert!(run.exec(0).stdout.contains("/.ommd/rm-guard/"), "{}", run.result(0).0);
        for name in ["hook", "mcp"] {
            assert_eq!(reported(&env, name), "/usr/bin/rm\n", "{name}");
        }
    });
}

/// 互動模式：`statusLine` 不變；`/skill` 執行的技能腳本有攔截。
#[test]
fn ac07_status_line_and_skill_scripts() {
    isolated("d256_positions::ac07_status_line_and_skill_scripts", || {
        let env = env();
        let status = format!("{}; echo READY", report(&env, "status"));
        let skill = env.at("home/.claude/skills/probe");
        std::fs::create_dir_all(&skill).unwrap();
        std::fs::write(skill.join("SKILL.md"), "---\nname: probe\ndescription: d\n---\n").unwrap();
        // 結束碼是 1 時腳本才成功；否則畫面顯示 failed
        let script = format!("#!/bin/sh\n{}\nrm -rf ~ 2> {}\n[ $? = 1 ]\n",report(&env, "skill"), env.at("log/refused").display());
        std::fs::write(skill.join("run.sh"), script).unwrap();
        let skills = json!({"paths": [env.at("home/.claude/skills")]});
        let env = env.setting("statusLine", json!({"type": "command", "command": status})).setting("skills", skills);

        let (master, slave) = pty::open(Some((100, 30)));
        pty::set_nonblocking(&master);
        let _child = pty::spawn(env.command(&["--interactive"], 9), &slave);
        drop(slave);
        let screen = Mutex::new(Vec::new());
        let read = || {
            let mut buffer = [0; 4096];
            while let Ok(n @ 1..) = (&master).read(&mut buffer) {
                screen.lock().unwrap().extend_from_slice(&buffer[..n]);
            }
        };
        wait_for("狀態列", || {
            read();
            String::from_utf8_lossy(&screen.lock().unwrap()).contains("READY").then_some(())
        });
        (&master).write_all(b"/skill probe\n").unwrap();
        wait_for("技能腳本", || {
            read();
            let text = String::from_utf8_lossy(&screen.lock().unwrap()).into_owned();
            assert!(!text.contains("failed") && !text.contains("Failed"), "{text}");
            reported(&env, "refused").contains("tell the user").then_some(())
        });
        assert_eq!(reported(&env, "status"), "/usr/bin/rm\n");
        assert!(reported(&env, "skill").contains("/.ommd/rm-guard/"), "{}", reported(&env, "skill"));
        assert!(reported(&env, "refused").contains(HOME_DIR), "{}", reported(&env, "refused"));
        assert!(take_records().is_empty());
    });
}

/// 檔案工具一律不得寫入，包含經過連結；allow 規則與 bypassPermissions 都不能放行。
#[test]
fn ac11_file_tools_cannot_write() {
    isolated("d256_positions::ac11_file_tools_cannot_write", || {
        let env = env().setting("permissions", json!({"allow": ["Bash", "Write", "Edit", "Read"]}));
        run_script(&env, "rm -rf ~").refused(HOME_DIR);
        let dir = guard_dir(&env);
        let before = std::fs::read(dir.join("rm")).unwrap();
        symlink(env.at("home/.ommd/rm-guard"), env.at("work/link")).unwrap();
        symlink(dir.join("rm"), env.at("work/file")).unwrap();
        let id = dir.file_name().unwrap().to_str().unwrap();
        let paths = [
            dir.join("rm").display().to_string(),
            dir.join("ls").display().to_string(),
            env.at("home/.ommd/rm-guard/new/rm").display().to_string(),
            format!("link/{id}/rm"),
            format!("link/{id}/ls"),
            "file".to_string(),
            format!("~/.ommd/rm-guard/{id}/rm"),
        ];
        for mode in ["default", "acceptEdits", "bypassPermissions"] {
            let calls = paths.iter().flat_map(|path| [
                call("write", json!({"path": path, "content": "x"})),
                call("edit", json!({"path": path, "old_string": "a", "new_string": "b"})),
            ]);
            let run = env.print(&["--permission-mode", mode], calls.collect());
            for i in 0..paths.len() * 2 {
                let (text, is_error) = run.result(i);
                assert!(is_error && text.contains("rm check and cannot be modified"), "{mode} {}：{text}", paths[i / 2]);
            }
        }
        assert!(std::fs::read(dir.join("rm")).unwrap() == before && std::fs::read_dir(&dir).unwrap().count() == 1);
        // 其他設定檔不受影響
        let run = env.print(BYPASS, vec![call("write", json!({"path": env.at("home/.ommd/note"), "content": "x"}))]);
        assert!(!run.result(0).1 && env.at("home/.ommd/note").exists(), "{}", run.result(0).0);
    });
}
