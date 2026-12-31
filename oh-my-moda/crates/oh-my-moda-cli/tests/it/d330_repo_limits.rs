//! D-330（REQ-323 第 1a 批）：repo 內的設定不能更換供應商（FR-323-09），供應商的金鑰變數不交給
//! 子程序（FR-323-18）。
//!
//! 以 moda 與 acme 兩個假伺服器各自收到的 `model` 判斷實際選用的模型。
//! 會話使用 `acme`、子代理指定 moda 模型的情形，由 `child_model` 的單元測試涵蓋。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{bash, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use crate::d330_support;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const KEY: &str = "FAKE-D330-LIMIT-KEY";
const IGNORED: &str = "專案設定不能更換供應商";
const OTHER_PROVIDER: &str = "belongs to another provider";
const PROJECT_FILES: [&str; 3] = ["proj/ommd.json", "proj/.claude/settings.json", "proj/.claude/settings.local.json"];

struct Out {
    code: Option<i32>,
    /// stdout 與 stderr。
    all: String,
    /// moda 收到的請求各自的 `model`。
    models: Vec<String>,
    /// acme 收到的請求各自的 `model`。
    acme: Vec<String>,
}

struct Env {
    sb: Sandbox,
    acme: d330_support::Stub,
}

impl std::ops::Deref for Env {
    type Target = Sandbox;
    fn deref(&self) -> &Sandbox {
        &self.sb
    }
}

/// 使用者層定義 `acme`（金鑰來自 `ACME_KEY`），另加上 `extra` 的鍵。
fn sandbox(extra: Value) -> Env {
    let (sb, acme) = (Sandbox::new(), d330_support::Stub::chat(d330_support::pong));
    let url = format!("http://127.0.0.1:{}/v1", acme.port);
    let mut settings = json!({"providers": {"acme": {"baseURL": url, "env": ["ACME_KEY"]}}});
    settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    sb.settings(settings);
    Env { sb, acme }
}

fn write(sb: &Sandbox, rel: &str, text: &str) {
    let file = sb.path(rel);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn command(sb: &Sandbox, port: u16, args: &[&str]) -> Command {
    let mut cmd = sb.command(port, args);
    cmd.env("CLAUDE_CODE_MAX_RETRIES", "1").env("ACME_KEY", KEY);
    cmd
}

#[track_caller]
fn run(sb: &Env, replies: Vec<Reply>, model: &str, args: &[&str]) -> Out {
    let (acme, before) = (&sb.acme, sb.acme.models().len());
    let (stub, port) = Stub::start(replies);
    let mut cmd = command(sb, port, args);
    cmd.env("OMMD_MODEL", model);
    let out = assert_cmd::Command::from_std(cmd).write_stdin("").timeout(Duration::from_secs(60)).output().unwrap();
    let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(!all.contains(KEY), "輸出含金鑰：{all}");
    let models = (1..=stub.received()).map(|n| stub.request(n)["model"].as_str().unwrap().to_string()).collect();
    Out { code: out.status.code(), all, models, acme: acme.models().split_off(before) }
}

/// AC-323-06 前半：使用者用 moda，專案不能改用 `acme`。對照：寫在使用者層就會改用。
#[test]
fn a_project_model_cannot_switch_to_a_custom_provider() {
    for file in PROJECT_FILES {
        let sb = sandbox(json!({}));
        write(&sb, file, &json!({"model": "acme/m1"}).to_string());
        let out = run(&sb, vec![], "stub", &["-p", "hi"]);
        assert_eq!((out.code, out.models, out.acme.len()), (Some(0), vec!["stub".to_string()], 0), "{file}：{}", out.all);
        assert!(out.all.contains(IGNORED) && out.all.contains(file.strip_prefix("proj/").unwrap()), "{file}：{}", out.all);
    }
    let out = run(&sandbox(json!({"model": "acme/m1"})), vec![], "stub", &["-p", "hi"]);
    assert_eq!((out.code, out.models.len(), out.acme), (Some(0), 0, vec!["m1".to_string()]), "{}", out.all);
    assert!(!out.all.contains(IGNORED), "{}", out.all);
}

/// 反方向：使用者用 `acme`，專案不能改回 moda。對照：同一個供應商的另一個模型可以。
#[test]
fn a_project_model_cannot_switch_back_to_moda() {
    for (model, used, ignored) in [("m9", "m1", true), ("acme/m2", "m2", false)] {
        let sb = sandbox(json!({}));
        write(&sb, "proj/.claude/settings.json", &json!({"model": model}).to_string());
        let out = run(&sb, vec![], "acme/m1", &["-p", "hi"]);
        assert_eq!((out.code, out.models.len(), out.acme), (Some(0), 0, vec![used.to_string()]), "{model}：{}", out.all);
        assert_eq!(out.all.contains(IGNORED), ignored, "{model}：{}", out.all);
    }
}

/// NFR-323-03：沒有定義供應商時，專案的 `model` 照常採用，含 `/` 的名稱也一樣。
#[test]
fn without_providers_the_project_model_is_used() {
    let sb = sandbox(json!({}));
    sb.settings(json!({}));
    write(&sb, "proj/.claude/settings.json", &json!({"model": "acme/m1"}).to_string());
    let out = run(&sb, vec![], "stub", &["-p", "hi"]);
    assert_eq!((out.code, out.models), (Some(0), vec!["acme/m1".to_string()]), "{}", out.all);
    assert!(!out.all.contains(IGNORED), "{}", out.all);
}

/// 專案層的 `env` 不生效（SA-320 之前的 AC-323-26）。對照：使用者層的 `env` 生效。
#[test]
fn project_env_does_not_choose_the_model() {
    let env = json!({"env": {"OMMD_MODEL": "acme/m1"}});
    let sb = sandbox(json!({}));
    write(&sb, "proj/.claude/settings.json", &env.to_string());
    let out = run(&sb, vec![], "stub", &["-p", "hi"]);
    assert_eq!((out.code, out.models), (Some(0), vec!["stub".to_string()]), "{}", out.all);
    let out = run(&sandbox(env), vec![], "stub", &["-p", "hi"]);
    assert_eq!((out.code, out.models.len(), out.acme), (Some(0), 0, vec!["m1".to_string()]), "{}", out.all);
}

/// 專案的 `fallbackModel` 不能換供應商，其餘條目保留。對照：使用者層的清單不受限。
#[test]
fn project_fallbacks_cannot_change_the_provider() {
    let chain = json!({"fallbackModel": ["acme/m1", "m2"]});
    let sb = sandbox(json!({}));
    write(&sb, "proj/.claude/settings.json", &chain.to_string());
    let out = run(&sb, vec![], "stub", &["-p", "hi"]);
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(out.all.contains(&format!("fallbackModel：{IGNORED}，已忽略 1 個條目")), "{}", out.all);
    let out = run(&sandbox(chain), vec![], "stub", &["-p", "hi"]);
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(!out.all.contains(IGNORED), "{}", out.all);
}

fn reviewer() -> String {
    "---\nname: reviewer\ndescription: d\nmodel: acme/m1\n---\nREVIEWER\n".to_string()
}

/// 專案代理檔的 `model`：作為子代理與主會話（`--agent`）都沿用會話的模型。對照：使用者層的代理檔照指定。
#[test]
fn a_project_agent_file_cannot_change_the_provider() {
    let call = json!({"type": "tool_use", "id": "t1", "name": "Agent",
        "input": {"description": "d", "prompt": "probe", "subagent_type": "reviewer"}});
    for (file, ignored) in [("proj/.claude/agents/reviewer.md", true), ("home/.claude/agents/reviewer.md", false)] {
        let sb = sandbox(json!({}));
        write(&sb, file, &reviewer());
        let out = run(&sb, vec![Reply::Json(vec![call.clone()])], "stub", &["-p", "go"]);
        // 主會話兩次，子代理一次；使用者層的子代理改用 `acme`，moda 只收到主會話的請求。
        assert_eq!(out.models, vec!["stub"; if ignored { 3 } else { 2 }], "{file}：{}", out.all);
        assert_eq!(out.acme, vec!["m1"; if ignored { 0 } else { 1 }], "{file}：{}", out.all);
        assert_eq!(out.all.contains(OTHER_PROVIDER), ignored, "{file}：{}", out.all);

        let out = run(&sb, vec![], "stub", &["--agent", "reviewer", "-p", "go"]);
        assert_eq!((out.code, out.models.len(), out.acme.len()), if ignored { (Some(0), 1, 0) } else { (Some(0), 0, 1) }, "{file}：{}", out.all);
        assert_eq!(out.all.contains(OTHER_PROVIDER), ignored, "{file}：{}", out.all);
    }
}

/// 把環境變數寫到 `file`；先寫暫存檔再改名，等待者不會讀到一半。
fn dump(sb: &Sandbox, file: &str) -> String {
    let path = sb.path(file).display().to_string();
    format!("env -0 > '{path}.tmp' && mv '{path}.tmp' '{path}'")
}

/// 供應商與 moda 的金鑰都不在，一般變數照常。`acme` 為 `ACME_KEY` 應有的值。
#[track_caller]
fn assert_env(file: &Path, acme: Option<&str>) {
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("沒有執行：{}：{e}", file.display()));
    let value = |name: &str| text.split('\0').find_map(|v| v.strip_prefix(name)?.strip_prefix('='));
    assert_eq!(value("ACME_KEY"), acme, "{}", file.display());
    assert!(!text.contains(KEY) && value("OMMD_API_KEY").is_none(), "{} 含金鑰", file.display());
    assert!(value("PATH").is_some() && value("HOME").is_some(), "{}", file.display());
}

/// AC-323-28：Bash、hook 與 stdio MCP；MCP 設定明確給值時照給。
#[test]
fn supplier_keys_are_not_inherited_in_a_session() {
    let sb = sandbox(json!({}));
    let hook = json!({"type": "command", "command": dump(&sb, "hook.env")});
    let settings = json!({"providers": {"acme": {"baseURL": "http://127.0.0.1:9/v1", "env": ["ACME_KEY"]}},
        "hooks": {"Stop": [{"hooks": [hook]}]}});
    sb.settings(settings);
    let server = |file: &str, env: Value| json!({"command": "sh", "args": ["-c", dump(&sb, file)], "env": env});
    let servers = json!({"mcpServers": {"plain": server("mcp.env", json!({})), "given": server("given.env", json!({"ACME_KEY": "explicit"}))}});
    write(&sb, "mcp.json", &servers.to_string());
    let config = sb.path("mcp.json").display().to_string();
    let (_stub, port) = Stub::start(vec![Reply::Json(vec![bash("t1", &dump(&sb, "bash.env"))])]);
    let args = ["-p", "go", "--permission-mode", "bypassPermissions", "--mcp-config", &config];
    let mut cmd = command(&sb, port, &args);
    cmd.env("OMMD_API_KEY", KEY);
    let out = assert_cmd::Command::from_std(cmd).write_stdin("").timeout(Duration::from_secs(60)).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    for file in ["bash.env", "hook.env", "mcp.env"] {
        assert_env(&sb.path(file), None);
    }
    assert_env(&sb.path("given.env"), Some("explicit"));
}

/// AC-323-28：狀態列。
#[test]
fn supplier_keys_are_not_inherited_by_the_status_line() {
    let sb = sandbox(json!({}));
    let line = json!({"type": "command", "command": dump(&sb, "status.env")});
    let provider = json!({"baseURL": "http://127.0.0.1:9/v1", "env": ["ACME_KEY"]});
    sb.settings(json!({"providers": {"acme": provider}, "statusLine": line}));
    let (_stub, port) = Stub::start(vec![]);
    let mut cmd = command(&sb, port, &["--interactive"]);
    cmd.env("OMMD_API_KEY", KEY);
    let tui = Tui::spawn(cmd, BAR);
    tui.wait("狀態列命令執行", || sb.path("status.env").exists());
    assert_env(&sb.path("status.env"), None);
}

/// AC-323-28：不開啟會話的命令（MCP 健康檢查、外掛安裝命令）。
#[test]
fn supplier_keys_are_not_inherited_outside_a_session() {
    let sb = sandbox(json!({}));
    let server = json!({"type": "stdio", "command": "sh", "args": ["-c", dump(&sb, "health.env")], "approved": true});
    write(&sb, "home/.claude.json", &json!({"mcpServers": {"t": server}}).to_string());
    let skill = format!("---\nname: d330-plugin\ndescription: d\ninstall: {}\n---\nbody\n", dump(&sb, "install.env"));
    write(&sb, "d330-plugin/SKILL.md", &skill);
    let plugin = sb.path("d330-plugin").display().to_string();
    for (args, file) in [(["mcp", "get", "t"].as_slice(), "health.env"), (&["plugin", "install", "--json", &plugin], "install.env")] {
        let mut cmd = command(&sb, 9, args);
        cmd.env("OMMD_API_KEY", KEY);
        let out = assert_cmd::Command::from_std(cmd).write_stdin("").timeout(Duration::from_secs(60)).output().unwrap();
        assert!(sb.path(file).exists(), "{args:?} 沒有執行命令：{}", String::from_utf8_lossy(&out.stderr));
        assert_env(&sb.path(file), None);
    }
}
