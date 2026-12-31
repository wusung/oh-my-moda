//! SA-178（REQ-178）：會話開始時帶入 `MEMORY.md`，以 stub 收到的請求判定。
//! 每個「沒有帶入」都有只差一個條件的對照。
#![cfg(unix)]

use crate::d217_support::stub::{self, blocks, Reply, Stub};
use crate::d217_support::Sandbox;
use crate::sa381_agent_files::{project_agent, SENTINEL};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const GO: &[&str] = &["-p", "hello"];
const LINE: &str = "- [甲](a.md) — 說明甲";
const SHOWN: &str = "\n> - [甲](a.md) — 說明甲\n";
const OFF: &str = r#"{"autoMemoryEnabled": false}"#;

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .envs([("GIT_AUTHOR_NAME", "t"), ("GIT_AUTHOR_EMAIL", "t@example.invalid")])
        .envs([("GIT_COMMITTER_NAME", "t"), ("GIT_COMMITTER_EMAIL", "t@example.invalid")])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

/// `proj` 是 git repo 的沙盒；記憶目錄在它自己的 HOME，不設 `OMMD_MEMORY_DIR`。
fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    git(&sb.path("proj"), &["init", "-q"]);
    sb
}

fn memory_dir(sb: &Sandbox, repo: &Path) -> PathBuf {
    let key = oh_my_moda_agent::tool::memory::default_project_key(repo);
    sb.path("home/.claude/projects").join(key).join("memory")
}

fn put(path: PathBuf, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// 寫入 `proj` 的索引，只有一列。
fn remember(sb: &Sandbox) {
    put(memory_dir(sb, &sb.path("proj")).join("MEMORY.md"), &format!("{LINE}\n"));
}

fn run_in(sb: &Sandbox, dir: &Path, port: u16, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = sb.command(port, args);
    let out = cmd.current_dir(dir).env_remove("OMMD_MEMORY_DIR").envs(envs.iter().copied()).stdin(Stdio::null()).output().unwrap();
    assert!(out.status.success(), "{args:?}：{}", String::from_utf8_lossy(&out.stderr));
    out
}

/// 在 `dir` 執行一次，回傳第一個請求的系統提示。
fn system_in(sb: &Sandbox, dir: &Path, args: &[&str]) -> String {
    let (stub, port) = Stub::start(vec![]);
    run_in(sb, dir, port, args, &[]);
    system(&stub.request(1))
}

fn system(request: &Value) -> String {
    match &request["system"] {
        Value::Array(parts) => parts.iter().filter_map(|part| part["text"].as_str()).collect::<Vec<_>>().join("\n\n"),
        other => other.as_str().unwrap_or_default().to_string(),
    }
}

/// 在子目錄執行也帶入根目錄的索引，排在 `AGENTS.md` 之後，並寫出檔案位置。
#[test]
fn a_subdirectory_gets_the_index_after_agents_md() {
    let sb = sandbox();
    remember(&sb);
    put(sb.path("proj/AGENTS.md"), "AGENTS-MARK\n");
    std::fs::create_dir_all(sb.path("proj/sub")).unwrap();
    let text = system_in(&sb, &sb.path("proj/sub"), GO);
    let index = memory_dir(&sb, &sb.path("proj")).join("MEMORY.md");
    let title = format!("Contents of {} (user's auto-memory, persists across conversations):", index.display());
    let at = |needle: &str| text.find(needle).unwrap_or_else(|| panic!("沒有 {needle}：{text}"));
    assert!(at("AGENTS-MARK") < at(&title) && at(&title) < at(SHOWN), "{text}");
}

/// `git worktree add` 建立的目錄帶入同一份。
#[test]
fn a_worktree_shares_the_index() {
    let sb = sandbox();
    remember(&sb);
    git(&sb.path("proj"), &["commit", "-q", "--allow-empty", "-m", "first"]);
    let tree = sb.path("tree");
    git(&sb.path("proj"), &["worktree", "add", "-q", tree.to_str().unwrap()]);
    assert!(system_in(&sb, &tree, GO).contains(SHOWN));
}

/// 三種關閉方法都不帶入，也不自動寫入新的記憶。對照：沒有關閉時兩者都有。
#[test]
fn turning_it_off_stops_loading_and_capturing() {
    for (off, file, env) in [
        (false, None, None),
        (true, Some("home/.ommd/settings.json"), None),
        (true, Some("proj/.claude/settings.json"), None),
        (true, None, Some(("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1"))),
    ] {
        let case = format!("{file:?} {env:?}");
        let sb = sandbox();
        remember(&sb);
        if let Some(file) = file {
            put(sb.path(file), OFF);
        }
        let (stub, port) = Stub::start(vec![Reply::Json(vec![stub::text(r#"{"summary": "use tabs"}"#)])]);
        run_in(&sb, &sb.path("proj"), port, GO, env.as_slice());
        assert_eq!(system(&stub.request(1)).contains(SHOWN), !off, "帶入：{case}");
        let captured = memory_dir(&sb, &sb.path("proj")).join("use-tabs.md").exists();
        assert_eq!(captured, !off, "寫入：{case}");
    }
}

/// `--bare`、`--safe-mode` 不帶入。對照：同一個沙盒不加旗標。
#[test]
fn bare_and_safe_mode_skip_it() {
    let sb = sandbox();
    remember(&sb);
    for (flag, loaded) in [(None, true), (Some("--bare"), false), (Some("--safe-mode"), false)] {
        let args: Vec<&str> = flag.into_iter().chain(GO.iter().copied()).collect();
        let text = system_in(&sb, &sb.path("proj"), &args);
        assert_eq!(text.contains(SHOWN), loaded, "{flag:?}：{text}");
    }
}

/// 子代理的請求沒有；前後兩個主會話的請求都有。
#[test]
fn subagents_do_not_get_it() {
    let sb = sandbox();
    remember(&sb);
    project_agent(&sb.path("proj"), "zt", "");
    let call = json!({"type": "tool_use", "id": "tu1", "name": "Agent", "input": {"description": "d", "prompt": "go", "subagent_type": "zt"}});
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    run_in(&sb, &sb.path("proj"), port, GO, &[]);
    assert_eq!(stub.received(), 3);
    let seen = [1, 2, 3].map(|n| {
        let request = stub.request(n);
        (system(&request).contains(SENTINEL), request.to_string().contains("說明甲"))
    });
    assert_eq!(seen, [(false, true), (true, false), (false, true)]);
}

/// `--system-prompt` 取代系統提示時，內容改放在使用者訊息。
#[test]
fn a_custom_system_prompt_keeps_it() {
    let sb = sandbox();
    remember(&sb);
    let (stub, port) = Stub::start(vec![]);
    run_in(&sb, &sb.path("proj"), port, &["-p", "hello", "--system-prompt", "CUSTOM"], &[]);
    let request = stub.request(1);
    assert!(!system(&request).contains(SHOWN), "{request}");
    let sent = blocks(&request).iter().any(|(role, block)| role == "user" && block["text"].as_str().is_some_and(|t| t.contains(SHOWN)));
    assert!(sent, "{request}");
}

/// 同一個使用者的兩個 repo 各自帶入自己的索引。
#[test]
fn each_repository_has_its_own_index() {
    let sb = sandbox();
    let repos = ["proj", "other"].map(|name| sb.path(name));
    std::fs::create_dir_all(&repos[1]).unwrap();
    git(&repos[1], &["init", "-q"]);
    for (repo, text) in repos.iter().zip(["MARK-A\n", "MARK-B\n"]) {
        put(memory_dir(&sb, repo).join("MEMORY.md"), text);
    }
    let seen = repos.each_ref().map(|repo| {
        let text = system_in(&sb, repo, GO);
        (text.contains("MARK-A"), text.contains("MARK-B"))
    });
    assert_eq!(seen, [(true, false), (false, true)]);
}

/// `ommd memory` 不帶 `--project` 時以 git 根目錄決定專案：子目錄寫入，根目錄列得出，下一個會話也帶入。
#[test]
fn memory_commands_use_the_repository_root() {
    let sb = sandbox();
    std::fs::create_dir_all(sb.path("proj/sub")).unwrap();
    run_in(&sb, &sb.path("proj/sub"), 9, &["memory", "write", "note", "--content", "hello decision"], &[]);
    let list = run_in(&sb, &sb.path("proj"), 9, &["memory", "list"], &[]);
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("- [note](note.md) — note"), "{list}");
    assert!(system_in(&sb, &sb.path("proj"), GO).contains("\n> - [note](note.md) — note\n"));
}
