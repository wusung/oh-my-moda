//! SA-050 / REQ-050 第 2 批：`--restricted` 的 bypassPermissions、寫入端、背景工作階段與逐字稿清理
//! （FR-050-06、08，AC-050-09）。
//!
//! 隔離 HOME、假 token、127.0.0.1 stub。每個拒絕都有只差 `--restricted` 的對照。
#![cfg(unix)]

use crate::d114_support::{Sandbox, SLOW};
use crate::d182_support::{Env, PROMPT};
use serde_json::json;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const REFUSED: &str = "Error: bypassPermissions not supported in restricted mode";

// ---- AC-050-09 ----

#[test]
fn ac050_09_bypass_permissions_is_refused_before_any_request() {
    for way in ["--dangerously-skip-permissions", "--permission-mode", "--settings"] {
        for restricted in [true, false] {
            let env = Env::new();
            env.put("extra.json", &json!({"permissions": {"defaultMode": "bypassPermissions"}}).to_string());
            let extra = env.at_work("extra.json").display().to_string();
            let mut args = match way {
                "--dangerously-skip-permissions" => vec![way],
                "--permission-mode" => vec![way, "bypassPermissions"],
                _ => vec![way, extra.as_str()],
            };
            if restricted {
                args.push("--restricted");
            }
            args.extend(["-p", PROMPT]);
            let (run, code) = env.command_status(&args, json!({}), vec![], &[]);
            if restricted {
                assert_eq!((code, run.requests.len()), (Some(1), 0), "{args:?}: {}", run.stderr);
                assert!(run.stderr.lines().any(|l| l == REFUSED), "{args:?}: {}", run.stderr);
            } else {
                assert_eq!(code, Some(0), "對照 {args:?}: {}", run.stderr);
                assert!(!run.requests.is_empty(), "對照 {args:?} 沒有送出請求");
            }
        }
    }
}

// ---- 背景工作階段 ----

#[test]
fn sa050_env_restricted_background_session_stays_restricted_after_respawn() {
    for restricted in [true, false] {
        let mut sb = Sandbox::new();
        if restricted {
            sb.env("OMMD_RESTRICTED", "1");
        }
        let id = sb.background(&["--trust-workspace", SLOW]);
        let before = sb.wait_slow_requests("舊行程送出請求", 0);
        sb.unenv("OMMD_RESTRICTED"); // 換一個沒有這個變數的 shell
        let respawned = sb.run(&["respawn", &id]);
        assert_eq!(respawned.code, Some(0), "{}", respawned.stderr);
        sb.wait_slow_requests("重啟後的行程送出請求", before);
        let request = sb.requests().into_iter().filter(|r| r.contains(SLOW)).next_back().unwrap();
        let has_bash = request.to_ascii_lowercase().contains("\"name\":\"bash\"");
        assert_eq!(has_bash, !restricted, "restricted={restricted}");
        let argv = sb.record(&id)["argv"].to_string();
        assert_eq!(argv.contains("--restricted"), restricted, "{argv}");
        sb.release();
    }
}

// ---- 寫入端 ----

/// 隔離的 HOME 與工作目錄，預先放好各子命令會改寫的檔案。
struct Writes(tempfile::TempDir);

const FILES: [&str; 4] = ["home/.ommd/settings.json", "home/.ommd.json", "home/.ommd/plugins/registry.json", "work/.claude/settings.local.json"];

impl Writes {
    fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-sa050-").tempdir().unwrap();
        let entry = json!({"name": "x", "version": "", "enabled": true, "source": "default", "installed_at": "0", "path": dir.path().join("x")});
        let fixtures = [
            json!({"autoMode": {"allow": ["a"]}}),
            json!({"mcpServers": {"old": {"command": "true"}}}),
            json!({"plugins": [entry]}),
            json!({"enabledMcpjsonServers": ["a"]}),
        ];
        for (rel, value) in FILES.iter().zip(fixtures) {
            let path = dir.path().join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, value.to_string()).unwrap();
        }
        Self(dir)
    }

    fn files(&self) -> Vec<Option<String>> {
        FILES.iter().map(|rel| std::fs::read_to_string(self.0.path().join(rel)).ok()).collect()
    }

    fn run(&self, args: &[&str]) -> (Option<i32>, String) {
        let out = Command::new(BIN)
            .args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.0.path().join("home"))
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_BASE_URL", "http://127.0.0.1:9")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.0.path().join("work"))
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

#[test]
fn sa050_restricted_subcommands_do_not_write() {
    // 第二欄：不受限時也能在這組 fixture 上改寫檔案，作為對照。
    let commands: [(&[&str], bool); 13] = [
        (&["mcp", "add", "y", "true"], true),
        (&["mcp", "add-json", "y", r#"{"command":"true"}"#], true),
        (&["mcp", "add-from-claude-desktop"], false),
        (&["mcp", "remove", "old"], false),
        (&["mcp", "reset-project-choices"], false),
        (&["plugin", "install", "./p"], false),
        (&["plugin", "uninstall", "x"], true),
        (&["plugin", "disable", "x"], true),
        (&["plugin", "update"], false),
        (&["auto-mode", "reset", "-y"], true),
        (&["statusline", "desc"], true),
        (&["autocompact", "50%"], true),
        (&["import", "codex", "--yes=x"], false),
    ];
    for (command, has_control) in commands {
        let sandbox = Writes::new();
        let before = sandbox.files();
        let args: Vec<&str> = ["--restricted"].into_iter().chain(command.iter().copied()).collect();
        let (code, stderr) = sandbox.run(&args);
        assert_eq!(code, Some(1), "{command:?}: {stderr}");
        assert!(stderr.contains("受限模式"), "{command:?}: {stderr}");
        assert_eq!(sandbox.files(), before, "{command:?} 改寫了檔案");
        if has_control {
            let (code, stderr) = sandbox.run(command);
            assert_eq!(code, Some(0), "對照 {command:?}: {stderr}");
            assert_ne!(sandbox.files(), before, "對照 {command:?} 沒有改寫檔案");
        }
    }
}

// ---- 裁決 3：暫停逐字稿清理 ----

fn old_record(home: &Path) -> std::path::PathBuf {
    let sessions = home.join(".moda/sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    let then = SystemTime::now().duration_since(UNIX_EPOCH).unwrap() - Duration::from_secs(40 * 86_400);
    let record = json!({"id": "old", "created_unix": then.as_secs(), "last_used_unix": then.as_secs(), "runs": 1, "pr": null, "name": null, "cwd": "/", "task": null});
    std::fs::write(sessions.join("old.json"), record.to_string()).unwrap();
    let transcript = sessions.join("old.messages.jsonl");
    std::fs::write(&transcript, "t\n").unwrap();
    let file = std::fs::File::options().write(true).open(&transcript).unwrap();
    file.set_modified(UNIX_EPOCH + then).unwrap();
    transcript
}

#[test]
fn sa050_restricted_keeps_expired_transcripts() {
    for (args, kept) in [(&["--restricted", "session", "list"][..], true), (&["session", "list"][..], false)] {
        let sandbox = Writes::new();
        let transcript = old_record(&sandbox.0.path().join("home"));
        let (code, stderr) = sandbox.run(args);
        assert_eq!(code, Some(0), "{stderr}");
        assert_eq!(transcript.exists(), kept, "{args:?}");
    }
}
