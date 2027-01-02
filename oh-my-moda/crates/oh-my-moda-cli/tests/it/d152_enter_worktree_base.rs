//! D-152（REQ-189 FR-189-02／07）：`EnterWorktree` 的分支基礎。
//!
//! 每個案例都從設定檔載入、經由 `ommd` 執行檔呼叫工具，再以 commit hash 比對新分支的基礎。
//! 流量只到 127.0.0.1 的 stub；HOME、git 設定與 repo 都在暫存目錄。

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const WT_BRANCH: &str = "worktree-t";

struct Fixture {
    _tmp: TempDir,
    home: PathBuf,
    repo: PathBuf,
}

impl Fixture {
    /// 空 repo，HEAD 指向尚無 commit 的 `branch`。
    fn empty(branch: &str) -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-d152-").tempdir().expect("temp dir");
        let (home, repo) = (tmp.path().join("home"), tmp.path().join("repo"));
        std::fs::create_dir_all(home.join(".claude")).unwrap();
        std::fs::create_dir_all(&repo).unwrap();
        let fx = Self { _tmp: tmp, home, repo };
        fx.git(&["init", "-q"]);
        fx.git(&["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")]);
        fx
    }

    /// `branch` 有一個 commit，目前停在多一個 commit 的 `feature`。
    fn on_feature(branch: &str) -> Self {
        let fx = Self::empty(branch);
        fx.commit("base");
        fx.git(&["checkout", "-q", "-b", "feature"]);
        fx.commit("feature work");
        fx
    }

    /// 讓遠端的主分支指向 `rev`（`fresh` 只認遠端，D-432）。
    fn origin_main_at(&self, rev: &str) {
        self.git(&["update-ref", "refs/remotes/origin/main", &self.hash(rev)]);
    }

    fn isolate(&self, cmd: &mut Command) {
        cmd.current_dir(&self.repo)
            .env("HOME", &self.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE");
    }

    fn git(&self, args: &[&str]) -> String {
        let mut cmd = Command::new("git");
        self.isolate(&mut cmd);
        let out = cmd
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .output()
            .expect("run git");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn commit(&self, message: &str) -> String {
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
        self.hash("HEAD")
    }

    fn hash(&self, rev: &str) -> String {
        self.git(&["rev-parse", rev])
    }

    fn user_settings(&self, json: &str) {
        std::fs::write(self.home.join(".claude/settings.json"), json).unwrap();
    }

    fn project_settings(&self, json: &str) {
        std::fs::create_dir_all(self.repo.join(".claude")).unwrap();
        std::fs::write(self.repo.join(".claude/settings.json"), json).unwrap();
    }

    /// 以 `ommd --print` 呼叫一次 EnterWorktree，回傳送回模型的 tool_result 請求內容。
    fn enter_worktree(&self) -> String {
        let (port, bodies) = start_stub();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        self.isolate(&mut cmd);
        for key in [
            "OMMD_API_KEY",
            "MODA_API_KEY",
            "OMMD_SETTINGS_FILE",
            "OMMD_MANAGED_SETTINGS_FILE",
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_MODEL",
        ] {
            cmd.env_remove(key);
        }
        let out = cmd
            .env("OMMD_MEMORY_DIR", self.home.join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .args(["--print", "enter", "--permission-prompts", "auto", "--tools", "default"])
            .stdin(std::process::Stdio::null())
            .output()
            .expect("spawn ommd");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "ommd failed: {stderr}");
        let bodies = bodies.lock().unwrap();
        assert!(bodies.len() >= 2, "tool_result was never sent back; stderr: {stderr}");
        bodies[1].clone()
    }

    /// 建立 worktree，並斷言新分支與新工作目錄都在 `expected`（commit hash）。
    #[track_caller]
    fn assert_base(&self, case: &str, expected: &str) {
        let result = self.enter_worktree();
        let path = self.repo.join(".claude/worktrees").join(WT_BRANCH);
        assert!(path.join(".git").exists(), "[{case}] worktree not created: {}", tool_result(&result));
        assert_eq!(self.hash(WT_BRANCH), expected, "[{case}] wrong base commit");
        assert_eq!(self.git(&["-C", path.to_str().unwrap(), "rev-parse", "HEAD"]), expected, "[{case}]");
    }
}

fn tool_result(body: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    v["messages"].as_array().and_then(|m| m.last()).map(|m| m["content"].to_string()).unwrap_or_default()
}

fn reply(stream: &mut TcpStream, status: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

/// 第一個 POST 回 EnterWorktree 的 tool_use，之後都回結束文字；GET 回 404。
fn start_stub() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&bodies);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { break };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut first, mut len) = (String::new(), 0usize);
            let _ = reader.read_line(&mut first);
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap_or(0);
                }
            }
            if !first.starts_with("POST") {
                reply(&mut stream, "404 Not Found", "{}");
                continue;
            }
            let mut body = vec![0u8; len];
            let _ = reader.read_exact(&mut body);
            let mut seen = seen.lock().unwrap();
            let (content, stop) = if seen.is_empty() {
                let call = serde_json::json!({"type": "tool_use", "id": "toolu_1", "name": "EnterWorktreeTool", "input": {"name": "t"}});
                (call, "tool_use")
            } else {
                (serde_json::json!({"type": "text", "text": "done"}), "end_turn")
            };
            seen.push(String::from_utf8_lossy(&body).into_owned());
            let msg = serde_json::json!({
                "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
                "content": [content], "stop_reason": stop,
                "usage": {"input_tokens": 1, "output_tokens": 1}
            });
            reply(&mut stream, "200 OK", &msg.to_string());
        }
    });
    (port, bodies)
}

/// AC1／AC2：`fresh` 類的五種設定都以遠端主分支為基礎。
#[track_caller]
fn assert_fresh(case: &str, settings: Option<&str>) {
    let fx = Fixture::on_feature("main");
    if let Some(json) = settings {
        fx.user_settings(json);
    }
    assert_ne!(fx.hash("main"), fx.hash("feature"));
    fx.origin_main_at("main");
    fx.assert_base(case, &fx.hash("main"));
}

#[test]
fn fresh_without_settings_file() {
    assert_fresh("no settings file", None);
}

#[test]
fn fresh_without_worktree_section() {
    assert_fresh("no worktree section", Some(r#"{"outputStyle": "default"}"#));
}

#[test]
fn fresh_with_empty_worktree_section() {
    assert_fresh("empty section", Some(r#"{"worktree": {}}"#));
}

#[test]
fn fresh_when_explicit() {
    assert_fresh("fresh", Some(r#"{"worktree": {"baseRef": "fresh"}}"#));
}

#[test]
fn fresh_when_base_ref_is_blank() {
    assert_fresh("empty string", Some(r#"{"worktree": {"baseRef": ""}}"#));
    assert_fresh("whitespace", Some(r#"{"worktree": {"baseRef": "  "}}"#));
    assert_fresh("legacy empty string", Some(r#"{"worktree": {"base_ref": ""}}"#));
}

/// AC1／AC2：`head` 以功能分支的 commit 為基礎；舊鍵名 `base_ref` 仍有效。
#[test]
fn head_uses_current_commit() {
    for key in ["baseRef", "base_ref"] {
        let fx = Fixture::on_feature("main");
        fx.user_settings(&format!(r#"{{"worktree": {{"{key}": "head"}}}}"#));
        fx.assert_base(key, &fx.hash("feature"));
    }
}

/// 不同層混用新舊鍵名時，高層（專案）仍覆蓋低層（使用者）。
#[test]
fn project_layer_wins_across_key_spellings() {
    for (user, project) in [("baseRef", "base_ref"), ("base_ref", "baseRef")] {
        let fx = Fixture::on_feature("main");
        fx.user_settings(&format!(r#"{{"worktree": {{"{user}": "fresh"}}}}"#));
        fx.project_settings(&format!(r#"{{"worktree": {{"{project}": "head"}}}}"#));
        fx.assert_base(project, &fx.hash("feature"));
    }
}

/// AC3：`origin/HEAD` 優先於本機 `main`；新分支不追蹤遠端主分支。
#[test]
fn fresh_prefers_origin_head() {
    let fx = Fixture::on_feature("main");
    let trunk = fx.commit("remote trunk");
    fx.git(&["remote", "add", "origin", "/nonexistent/d152.git"]);
    fx.git(&["update-ref", "refs/remotes/origin/trunk", &trunk]);
    fx.git(&["symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/trunk"]);
    fx.git(&["reset", "-q", "--hard", "HEAD~1"]);
    fx.assert_base("origin/HEAD", &trunk);
    assert_eq!(fx.git(&["for-each-ref", "--format=%(upstream)", "refs/heads/worktree-t"]), "");
}

/// AC3：沒有 remote、也沒有 main／master 時退回目前 HEAD。
#[test]
fn fresh_falls_back_to_head() {
    let fx = Fixture::on_feature("develop");
    fx.assert_base("no default branch", &fx.hash("feature"));
}

/// D-432：沒有遠端時不採用本機 `main`。
#[test]
fn d432_fresh_without_a_remote_uses_head() {
    let fx = Fixture::on_feature("main");
    fx.assert_base("no remote", &fx.hash("feature"));
}

/// AC4：detached HEAD。
#[test]
fn detached_head() {
    for (value, rev) in [("fresh", "main"), ("head", "feature")] {
        let fx = Fixture::on_feature("main");
        fx.git(&["checkout", "-q", "--detach"]);
        fx.origin_main_at("main");
        fx.user_settings(&format!(r#"{{"worktree": {{"baseRef": "{value}"}}}}"#));
        fx.assert_base(value, &fx.hash(rev));
    }
}

/// 其他字串原樣當作 git 修訂版本。
#[test]
fn other_value_is_a_git_revision() {
    let fx = Fixture::on_feature("main");
    let expected = fx.hash("feature");
    fx.commit("newer");
    fx.user_settings(r#"{"worktree": {"baseRef": "HEAD~1"}}"#);
    fx.assert_base("HEAD~1", &expected);
}

/// 裁決 6：沒有任何 commit 時說明原因。
#[test]
fn repo_without_commits_explains_why() {
    for value in ["fresh", "head"] {
        let fx = Fixture::empty("main");
        fx.user_settings(&format!(r#"{{"worktree": {{"baseRef": "{value}"}}}}"#));
        let result = tool_result(&fx.enter_worktree());
        assert!(result.contains("no commits yet"), "[{value}] {result}");
    }
}
