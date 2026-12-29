//! SA-377（REQ-076 FR-076-09、AC-076-10、12）：狀態列 JSON 的欄位與省略規則。
//!
//! 隔離 HOME、假金鑰；以 pty 啟動互動模式，讀取 statusLine 命令第一次收到的 JSON，不呼叫模型。
#![cfg(unix)]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(40);

struct Env {
    root: tempfile::TempDir,
}

impl Env {
    /// `extra` 併入使用者設定檔。
    fn new(extra: Value) -> Self {
        let root = tempfile::Builder::new().prefix("ommd-sa377-").tempdir().unwrap();
        for dir in ["home/.claude", "work", "tmp", "from-flag", "from-settings"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let status = root.path().join("status.json");
        let command = format!("cat > '{0}.new' && mv '{0}.new' '{0}'", status.display());
        let mut settings = json!({"statusLine": {"type": "command", "command": command}});
        settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        std::fs::write(root.path().join("home/.claude/settings.json"), settings.to_string()).unwrap();
        Self { root }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.path().join(rel)
    }

    /// 真實路徑（暫存目錄本身可能是連結）。
    fn real(&self, rel: &str) -> Value {
        json!(self.path(rel).canonicalize().unwrap())
    }

    /// 啟動互動模式，回傳第一次的狀態列 JSON。
    fn first_status(&self, args: &[&str], envs: &[(&str, &str)]) -> Value {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.args(args)
            .current_dir(self.path("work"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("TMPDIR", self.path("tmp"))
            .env("OMMD_SESSIONS_DIR", self.path("sessions"))
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_BASE_URL", "http://127.0.0.1:9")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "claude-sonnet-4")
            .env("TERM", "xterm-256color")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1")
            .envs(envs.iter().copied());
        let (mut master, slave) = pty::open(Some((100, 30)));
        let _child = pty::spawn(cmd, &slave);
        drop(slave);
        let mut reader = master.try_clone().unwrap();
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                let _ = tx.send(buf[..n].to_vec());
            }
        });
        let start = Instant::now();
        loop {
            if let Ok(text) = std::fs::read_to_string(self.path("status.json")) {
                let _ = std::io::Write::write_all(&mut master, b"/exit\n");
                return serde_json::from_str(&text).unwrap();
            }
            if start.elapsed() > DEADLINE {
                let screen: Vec<u8> = rx.try_iter().flatten().collect();
                panic!("狀態列沒有更新；畫面：\n{}", String::from_utf8_lossy(&screen));
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// AC-076-10：沒有值的欄位整個省略，不送 `null`。
#[test]
fn fields_without_a_value_are_omitted() {
    let status = Env::new(json!({})).first_status(&[], &[]);
    // 對照：同一份 JSON 裡有值的欄位都在。
    for key in ["session_id", "transcript_path", "cwd", "version"] {
        assert!(status[key].is_string(), "{key}：{status}");
    }
    for key in ["hook_event_name", "session_name", "agent", "vim", "worktree", "pr", "rate_limits", "prompt_id"] {
        assert!(status.get(key).is_none(), "{key}：{status}");
    }
    for key in ["repo", "git_worktree"] {
        assert!(status["workspace"].get(key).is_none(), "{key}：{status}");
    }
    assert_eq!(status["workspace"]["added_dirs"], json!([]), "{status}");
    assert_eq!(status["thinking"], json!({"enabled": false}), "{status}");
    assert_eq!(status["fast_mode"], json!(false), "{status}");
}

/// AC-076-12：`--name`、`--agent` 與兩種來源的附加目錄。
#[test]
fn fields_with_a_value_are_sent() {
    let env = Env::new(json!({}));
    let settings = env.path("home/.claude/settings.json");
    let mut value: Value = serde_json::from_str(&std::fs::read_to_string(&settings).unwrap()).unwrap();
    value["permissions"] = json!({"additionalDirectories": [env.path("from-settings")]});
    std::fs::write(&settings, value.to_string()).unwrap();
    let flag = env.path("from-flag");
    let agents = json!({"reviewer": {"description": "d", "prompt": "p"}}).to_string();
    let args = ["--name", "my session", "--agents", &agents, "--agent", "reviewer", "--add-dir", flag.to_str().unwrap()];
    let status = env.first_status(&args, &[]);
    assert_eq!(status["session_name"], "my session", "{status}");
    assert_eq!(status["agent"], json!({"name": "reviewer"}), "{status}");
    let want = json!([env.real("from-settings"), env.real("from-flag")]);
    assert_eq!(status["workspace"]["added_dirs"], want, "{status}");
}

/// `thinking.enabled` 與實際請求的判斷相同：`MAX_THINKING_TOKENS` 優先於設定檔。
#[test]
fn thinking_follows_settings_and_environment() {
    for (setting, tokens, want) in [(true, None, true), (true, Some("0"), false), (false, Some("4096"), true)] {
        let env = Env::new(json!({"alwaysThinkingEnabled": setting}));
        let envs: Vec<(&str, &str)> = tokens.map(|t| ("MAX_THINKING_TOKENS", t)).into_iter().collect();
        let status = env.first_status(&[], &envs);
        assert_eq!(status["thinking"]["enabled"], want, "{setting} {tokens:?}：{status}");
    }
}
