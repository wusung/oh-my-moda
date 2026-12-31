//! SA-178：會話開始時帶入 `MEMORY.md` 的 CLI 端到端測試。
//!
//! 隔離 HOME、本機 scripted stub、假權杖；不碰真實端點、金鑰或 `~/.claude`。
//! 複用 `sa347_autocompact` 的 stub 基礎設施（`start_stub` / `text` / `BIN` / `Stub`）。
//! 記憶目錄不設 `OMMD_MEMORY_DIR`，與 `ommd memory` 共用 git 根目錄編碼的預設專案
//! 目錄 `~/.claude/projects/<key>/memory`，讓 auto-memory 載入與 `ommd memory` 讀寫同一份。

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

use crate::sa347_autocompact::{start_stub, text, BIN, Stub};

const SESSION: &str = "5a178b17-8b17-4b17-8b17-000000000178";

/// Agent 工具呼叫（stub 回覆給主會話，觸發子代理）。
fn agent_call(subagent_type: &str) -> Value {
    json!({
        "type": "tool_use",
        "id": "tu_178",
        "name": "Agent",
        "input": {"description": "d", "prompt": "go", "subagent_type": subagent_type}
    })
}

fn system_of(req: &Value) -> String {
    match &req["system"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .cloned()
            .collect::<Vec<_>>()
            .join("\n\n"),
        _ => String::new(),
    }
}

struct Run {
    requests: Vec<Value>,
    stdout: String,
    stderr: String,
    success: bool,
}

struct Env {
    home: TempDir,
    project: TempDir,
}

impl Env {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(project.path().join(".git")).unwrap();
        Self { home, project }
    }

    /// auto-memory 與 `ommd memory` 共用的記憶目錄（git 根目錄編碼）。
    fn memory_dir(&self) -> PathBuf {
        let key = oh_my_moda_agent::tool::memory::default_project_key(self.project.path());
        self.home
            .path()
            .join(".claude")
            .join("projects")
            .join(key)
            .join("memory")
    }

    fn write_agents(&self, content: &str) {
        std::fs::write(self.project.path().join("AGENTS.md"), content).unwrap();
    }

    fn write_memory(&self, content: &str) {
        let dir = self.memory_dir();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("MEMORY.md"), content).unwrap();
    }

    /// 以隔離環境執行 `ommd`；`extra_env` 為額外環境變數。
    fn run(&self, args: &[&str], script: Vec<Value>, extra_env: &[(&str, &str)]) -> Run {
        self.run_from(self.project.path(), args, script, extra_env)
    }

    /// 同 `run`，但指定目前目錄（用於 worktree / 子目錄）。
    fn run_from(
        &self,
        cwd: &Path,
        args: &[&str],
        script: Vec<Value>,
        extra_env: &[(&str, &str)],
    ) -> Run {
        let (port, requests) = start_stub(Stub::new(script));
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .current_dir(cwd)
            .stdin(Stdio::null());
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let out = cmd.output().expect("spawn ommd");
        let requests = requests.lock().unwrap().clone();
        Run {
            requests,
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            success: out.status.success(),
        }
    }
}

// ---- 帶入 ----

#[test]
fn memory_is_injected_after_agents_md() {
    let env = Env::new();
    env.write_agents("AGENTS-CONTENT\n");
    env.write_memory("- [甲](a.md) — 說明甲\n");
    let run = env.run(&["-p", "hello", "--session-id", SESSION], vec![text("ok")], &[]);
    assert!(run.success, "exit must be 0; stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "expected at least one request");
    let sys = system_of(&run.requests[0]);
    assert!(sys.contains("AGENTS-CONTENT"), "AGENTS.md must be injected: {sys}");
    assert!(
        sys.contains("Auto-memory is shown below."),
        "memory header missing: {sys}"
    );
    assert!(
        sys.contains("> - [甲](a.md) — 說明甲"),
        "memory content missing: {sys}"
    );
    let agents_pos = sys.find("AGENTS-CONTENT").expect("AGENTS-CONTENT");
    let mem_pos = sys.find("Auto-memory is shown below.").expect("memory header");
    assert!(agents_pos < mem_pos, "AGENTS.md must come before memory: {sys}");
    let mem_path = env.memory_dir().join("MEMORY.md");
    assert!(
        sys.contains(&format!("Contents of {}", mem_path.display())),
        "memory path header missing: {sys}"
    );
}

// ---- worktree ----

#[test]
fn worktree_loads_same_memory() {
    let env = Env::new();
    env.write_agents("AGENTS-CONTENT\n");
    env.write_memory("MEMORY-CONTENT\n");
    let worktree = tempfile::tempdir().unwrap();
    std::fs::write(
        worktree.path().join(".git"),
        format!("gitdir: {}\n", env.project.path().join(".git").display()),
    )
    .unwrap();
    let run = env.run_from(
        worktree.path(),
        &["-p", "hello", "--session-id", SESSION],
        vec![text("ok")],
        &[],
    );
    assert!(run.success, "stderr: {}", run.stderr);
    let sys = system_of(&run.requests[0]);
    assert!(
        sys.contains("MEMORY-CONTENT"),
        "worktree must load the same memory: {sys}"
    );
    assert!(
        sys.contains("Auto-memory is shown below."),
        "memory header missing in worktree: {sys}"
    );
}

// ---- 關閉：環境變數 / 使用者設定 / 專案設定 ----

#[test]
fn disable_env_var_does_not_inject_memory() {
    let env = Env::new();
    env.write_agents("AGENTS-CONTENT\n");
    env.write_memory("MEMORY-CONTENT\n");
    let run = env.run(
        &["-p", "hello", "--session-id", SESSION],
        vec![text("ok")],
        &[("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1")],
    );
    assert!(run.success, "stderr: {}", run.stderr);
    let sys = system_of(&run.requests[0]);
    assert!(
        !sys.contains("Auto-memory is shown below."),
        "memory must not be injected when disabled by env: {sys}"
    );
    assert!(!sys.contains("MEMORY-CONTENT"), { sys });
    assert!(sys.contains("AGENTS-CONTENT"), "AGENTS.md still injected: {sys}");
}

#[test]
fn user_setting_false_does_not_inject_memory() {
    let env = Env::new();
    std::fs::create_dir_all(env.home.path().join(".claude")).unwrap();
    std::fs::write(
        env.home.path().join(".claude/settings.json"),
        r#"{"autoMemoryEnabled": false}"#,
    )
    .unwrap();
    env.write_agents("AGENTS-CONTENT\n");
    env.write_memory("MEMORY-CONTENT\n");
    let run = env.run(&["-p", "hello", "--session-id", SESSION], vec![text("ok")], &[]);
    assert!(run.success, "stderr: {}", run.stderr);
    let sys = system_of(&run.requests[0]);
    assert!(
        !sys.contains("Auto-memory is shown below."),
        "memory must not be injected when disabled by user setting: {sys}"
    );
    assert!(!sys.contains("MEMORY-CONTENT"), { sys });
}

#[test]
fn project_setting_false_does_not_inject_memory() {
    let env = Env::new();
    std::fs::create_dir_all(env.project.path().join(".claude")).unwrap();
    std::fs::write(
        env.project.path().join(".claude/settings.json"),
        r#"{"autoMemoryEnabled": false}"#,
    )
    .unwrap();
    env.write_agents("AGENTS-CONTENT\n");
    env.write_memory("MEMORY-CONTENT\n");
    let settings_path = env.project.path().join(".claude/settings.json");
    let run = env.run(
        &["-p", "hello", "--session-id", SESSION],
        vec![text("ok")],
        &[("OMMD_SETTINGS_FILE", settings_path.to_str().unwrap())],
    );
    assert!(run.success, "stderr: {}", run.stderr);
    let sys = system_of(&run.requests[0]);
    assert!(
        !sys.contains("Auto-memory is shown below."),
        "memory must not be injected when disabled by project setting: {sys}"
    );
    assert!(!sys.contains("MEMORY-CONTENT"), { sys });
}

// ---- 不帶入：--bare / --safe-mode ----

#[test]
fn bare_does_not_inject_memory() {
    let env = Env::new();
    env.write_memory("MEMORY-CONTENT\n");
    let run = env.run(
        &["--bare", "-p", "hello", "--session-id", SESSION],
        vec![text("ok")],
        &[],
    );
    assert!(run.success, "stderr: {}", run.stderr);
    let sys = system_of(&run.requests[0]);
    assert!(
        !sys.contains("Auto-memory is shown below."),
        "--bare must not inject memory: {sys}"
    );
}

#[test]
fn safe_mode_does_not_inject_memory() {
    let env = Env::new();
    env.write_memory("MEMORY-CONTENT\n");
    let run = env.run(
        &["--safe-mode", "-p", "hello", "--session-id", SESSION],
        vec![text("ok")],
        &[],
    );
    assert!(run.success, "stderr: {}", run.stderr);
    let sys = system_of(&run.requests[0]);
    assert!(
        !sys.contains("Auto-memory is shown below."),
        "--safe-mode must not inject memory: {sys}"
    );
}

// ---- 子代理：主會話有、子代理沒有 ----

#[test]
fn subagent_does_not_receive_memory() {
    let env = Env::new();
    env.write_memory("MEMORY-CONTENT\n");
    std::fs::create_dir_all(env.project.path().join(".claude/agents")).unwrap();
    std::fs::write(
        env.project.path().join(".claude/agents/zt.md"),
        "---\nname: zt\ndescription: test agent\n---\n\nSENTINEL-178 you are zt.\n",
    )
    .unwrap();
    let run = env.run(
        &[
            "-p",
            "go",
            "--session-id",
            SESSION,
            "--permission-prompts",
            "auto",
            "--tools",
            "default",
        ],
        vec![agent_call("zt"), text("sub done"), text("end")],
        &[],
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "expected at least one request");
    let main_sys = system_of(&run.requests[0]);
    assert!(
        main_sys.contains("Auto-memory is shown below."),
        "main request must have memory: {main_sys}"
    );
    let sub = run
        .requests
        .iter()
        .skip(1)
        .find(|r| r.to_string().contains("SENTINEL-178"))
        .expect("subagent request carrying agent content not found");
    let sub_sys = system_of(sub);
    assert!(
        !sub_sys.contains("Auto-memory is shown below."),
        "subagent must not receive memory: {sub_sys}"
    );
}

// ---- --system-prompt：內容仍送出（在第一則使用者訊息）----

#[test]
fn system_prompt_still_sends_memory() {
    let env = Env::new();
    env.write_memory("MEMORY-CONTENT\n");
    let run = env.run(
        &[
            "-p",
            "hello",
            "--session-id",
            SESSION,
            "--system-prompt",
            "CUSTOM-SYSTEM",
        ],
        vec![text("ok")],
        &[],
    );
    assert!(run.success, "stderr: {}", run.stderr);
    let whole = run.requests.iter().map(|r| r.to_string()).collect::<Vec<_>>().join("\n");
    assert!(
        whole.contains("Auto-memory is shown below."),
        "memory must still be sent with --system-prompt: {whole}"
    );
    assert!(whole.contains("MEMORY-CONTENT"), { whole });
}

// ---- 隔離：repo A 的內容不會出現在 repo B ----

#[test]
fn repo_memory_is_isolated() {
    let env_a = Env::new();
    env_a.write_memory("MEMORY-A\n");
    let run_a = env_a.run(&["-p", "hello", "--session-id", SESSION], vec![text("ok")], &[]);
    let sys_a = system_of(&run_a.requests[0]);
    assert!(sys_a.contains("MEMORY-A"), "repo A memory missing: {sys_a}");

    let env_b = Env::new();
    env_b.write_memory("MEMORY-B\n");
    let run_b = env_b.run(&["-p", "hello", "--session-id", SESSION], vec![text("ok")], &[]);
    let sys_b = system_of(&run_b.requests[0]);
    assert!(sys_b.contains("MEMORY-B"), "repo B memory missing: {sys_b}");
    assert!(
        !sys_b.contains("MEMORY-A"),
        "repo B must not contain repo A memory: {sys_b}"
    );
    assert!(
        !sys_a.contains("MEMORY-B"),
        "repo A must not contain repo B memory: {sys_a}"
    );
}

// ---- `ommd memory`：子目錄 write 後，根目錄 list 看得到 ----

#[test]
fn memory_write_then_list_in_root() {
    let env = Env::new();
    env.write_agents("AGENTS\n");
    let subdir = env.project.path().join("sub");
    std::fs::create_dir_all(&subdir).unwrap();

    // 在子目錄寫入（不帶 --project，以 git 根目錄決定專案）。
    let run_write = env.run_from(
        &subdir,
        &["memory", "write", "--name", "note", "--content", "hello decision"],
        vec![],
        &[],
    );
    assert!(
        run_write.success,
        "memory write must exit 0; stderr: {}",
        run_write.stderr
    );

    // 在根目錄列出，應看到剛寫入的索引。
    let run_list = env.run(&["memory", "list"], vec![], &[]);
    assert!(
        run_list.success,
        "memory list must exit 0; stderr: {}",
        run_list.stderr
    );
    assert!(
        run_list.stdout.contains("- [note](note.md) — hello decision"),
        "list must contain the written entry; stdout: {}",
        run_list.stdout
    );
}
