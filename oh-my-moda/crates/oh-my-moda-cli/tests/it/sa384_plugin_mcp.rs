//! SA-384（REQ-333 第 1 批）：外掛附的 MCP 伺服器的載入與執行。
//!
//! 「有沒有啟動」看伺服器留下的 `pids`，不看工具清單；需要工具清單時讓模型先執行 `sleep 3`。
//! 每個「沒有啟動」都有只差一個條件、會啟動的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{result, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use crate::sa381_agent_files::{tool_names, write_file};
use crate::sa393_agent_mcp::{alive, say, tool, Server};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

pub(crate) const PING: &str = "mcp__plugin_demo_s__ping";
const SECRET: &str = "S384-SECRET-VALUE";
const SKILL: &str = "D384-SKILL-DESCRIPTION";
const VALUE: &str = "T384-ENV-VALUE";

pub(crate) struct Out {
    pub(crate) code: Option<i32>,
    pub(crate) stderr: String,
    pub(crate) requests: Vec<Value>,
}

/// 建立外掛目錄 `dir`（名稱 `name`，含一個技能）；`manifest` 併入 `plugin.json`。
pub(crate) fn plugin(sb: &Sandbox, dir: &str, name: &str, manifest: Value, files: &[(&str, Value)]) -> PathBuf {
    let root = sb.path(dir);
    let mut full = json!({"name": name});
    full.as_object_mut().unwrap().extend(manifest.as_object().cloned().unwrap_or_default());
    write_file(&root.join(".claude-plugin/plugin.json"), &full.to_string());
    write_file(&root.join("skills/s/SKILL.md"), &format!("---\nname: {name}-skill\ndescription: {SKILL}\n---\nbody\n"));
    for (path, value) in files {
        write_file(&root.join(path), &value.to_string());
    }
    root
}

/// `.mcp.json` 只有伺服器 `s` 的外掛 `demo`。
pub(crate) fn demo(sb: &Sandbox, entry: Value) -> PathBuf {
    plugin(sb, "demo", "demo", json!({}), &[(".mcp.json", json!({"mcpServers": {"s": entry}}))])
}

/// 模型先等 3 秒（讓背景連線完成），再依序回覆 `then`。
pub(crate) fn run(sb: &Sandbox, args: &[&str], then: Vec<Reply>, setup: impl FnOnce(&mut Command)) -> Out {
    let mut replies = vec![tool("w", "bash", json!({"command": "sleep 3"}))];
    replies.extend(then);
    let (stub, port) = Stub::start(replies);
    let mut cmd = sb.command(port, &["-p", "go", "--allowed-tools", "Bash(sleep 3)"]);
    cmd.args(args).stdin(Stdio::null());
    setup(&mut cmd);
    let out = cmd.output().unwrap();
    let requests = (1..=stub.received()).map(|n| stub.request(n)).collect();
    Out { code: out.status.code(), stderr: String::from_utf8_lossy(&out.stderr).into_owned(), requests }
}

pub(crate) fn run_dir(sb: &Sandbox, dir: &Path) -> Out {
    run(sb, &["--plugin-dir", dir.to_str().unwrap()], Vec::new(), |_| {})
}

/// 啟動時把參數、目錄、環境寫進 `dir`，之後執行假伺服器；`pipe` 接在伺服器輸出之後。
fn recording(dir: &Path, extra_args: &[&str], env: Value, pipe: &str) -> Value {
    let script = format!(
        "printf '%s\\n' \"$@\" > \"$Q_DIR/args\"; pwd > \"$Q_DIR/pwd\"; env > \"$Q_DIR/env\"; echo $$ >> \"$Q_DIR/pids\"; python3 -I \"$Q_STUB\"{pipe}"
    );
    let stub = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");
    let mut args = vec!["-c", &script, "sh"];
    args.extend(extra_args);
    let mut all = json!({"Q_DIR": dir, "Q_STUB": stub, "STUB_PAGES": "[[\"ping\"]]", "STUB_LOG": dir.join("log")});
    all.as_object_mut().unwrap().extend(env.as_object().cloned().unwrap_or_default());
    json!({"command": "sh", "args": args, "env": all})
}

fn record_dir(sb: &Sandbox) -> PathBuf {
    let dir = sb.path("rec");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn read(dir: &Path, file: &str) -> String {
    std::fs::read_to_string(dir.join(file)).unwrap_or_default()
}

/// 假的遠端伺服器：記下每個請求的標頭後回 404。回傳（埠，請求）。
pub(crate) fn listener() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            sink.lock().unwrap().push(String::from_utf8_lossy(&buf[..n]).to_ascii_lowercase());
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        }
    });
    (port, seen)
}

/// T1：三種寫法都讀得到，同名取後者。
#[test]
fn every_declaration_form_is_loaded_and_the_later_one_wins() {
    let sb = Sandbox::new();
    let [old, new, a, b] = ["old", "new", "a", "b"].map(|d| Server::new(&sb, d));
    let dir = plugin(
        &sb,
        "demo",
        "demo",
        json!({"mcpServers": ["./extra.json", {"s": new.entry()}]}),
        &[(".mcp.json", json!({"s": old.entry(), "a": a.entry()})), ("extra.json", json!({"mcpServers": {"b": b.entry()}}))],
    );
    let out = run_dir(&sb, &dir);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!([&old, &new, &a, &b].map(|s| s.pids().len()), [0, 1, 1, 1], "{}", out.stderr);
}

/// T1：無效項目寫在檔案中只略過該項；寫在 manifest 行內整個外掛不載入。
#[test]
fn invalid_entries_depend_on_where_they_are_written() {
    for inline in [false, true] {
        let sb = Sandbox::new();
        let good = Server::new(&sb, "good");
        let table = json!({"good": good.entry(), "bad": {"env": {"K": SECRET}}});
        let (manifest, files) = if inline {
            (json!({"mcpServers": table}), Vec::new())
        } else {
            (json!({}), vec![(".mcp.json", table)])
        };
        let out = run_dir(&sb, &plugin(&sb, "demo", "demo", manifest, &files));
        let file = if inline { "plugin.json" } else { ".mcp.json" };
        assert!(out.stderr.contains(file) && out.stderr.contains("'bad'") && !out.stderr.contains(SECRET), "{}", out.stderr);
        assert_eq!(out.code, Some(i32::from(inline)), "{}", out.stderr);
        assert_eq!(good.pids().len(), usize::from(!inline), "{}", out.stderr);
        let skill = out.requests.first().is_some_and(|r| r.to_string().contains(SKILL));
        assert_eq!(skill, !inline, "技能載入與否：{}", out.stderr);
    }
}

/// T2：manifest 路徑不得離開外掛；對照是指向外掛內的連結。
#[test]
fn manifest_paths_may_not_leave_the_plugin() {
    for (path, link_target, ok) in [("../x.json", None, false), ("x.json", None, false), ("./l.json", Some("../out.json"), false), ("./l.json", Some("x.json"), true)] {
        let sb = Sandbox::new();
        let s = Server::new(&sb, "q");
        let table = json!({"s": s.entry()});
        let dir = plugin(&sb, "demo", "demo", json!({"mcpServers": path}), &[("x.json", table.clone())]);
        write_file(&sb.path("out.json"), &table.to_string());
        write_file(&sb.path("x.json"), &table.to_string());
        if let Some(target) = link_target {
            std::os::unix::fs::symlink(target, dir.join("l.json")).unwrap();
        }
        let out = run_dir(&sb, &dir);
        assert_eq!(out.code, Some(i32::from(!ok)), "{path} {link_target:?}：{}", out.stderr);
        assert_eq!(s.pids().len(), usize::from(ok), "{path} {link_target:?}");
        assert_eq!(out.requests.is_empty(), !ok);
    }
}

/// T3、T4：參數原樣、代換一次；三個變數、工作目錄、資料目錄與金鑰。
#[test]
fn servers_get_literal_arguments_and_the_plugin_environment() {
    let sb = Sandbox::new();
    let rec = record_dir(&sb);
    let extra = ["a b", ";", "$(id)", "${T_NESTED}", "${NOPE_384}"];
    let dir = demo(&sb, recording(&rec, &extra, json!({}), ""));
    let out = run(&sb, &["--plugin-dir", dir.to_str().unwrap()], Vec::new(), |cmd| {
        cmd.env("T_NESTED", "${CLAUDE_PLUGIN_ROOT}").env("T_X", VALUE).env("OMMD_API_KEY", "fake-key-384");
    });
    assert_eq!(read(&rec, "args"), "a b\n;\n$(id)\n${CLAUDE_PLUGIN_ROOT}\n${NOPE_384}\n", "{}", out.stderr);
    let env = read(&rec, "env");
    let data = sb.path("home/.ommd/plugins/data/demo-inline");
    for (name, value) in [("CLAUDE_PLUGIN_ROOT", dir.clone()), ("CLAUDE_PLUGIN_DATA", data.clone()), ("CLAUDE_PROJECT_DIR", sb.path("proj"))] {
        assert!(env.lines().any(|l| l == format!("{name}={}", value.display())), "{name}");
    }
    assert!(env.contains(&format!("T_X={VALUE}")) && !env.contains("fake-key-384"), "{}", out.stderr);
    assert_eq!(read(&rec, "pwd").trim(), sb.path("proj").to_str().unwrap());
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(&data).unwrap().permissions().mode() & 0o777, 0o700);
}

/// T5：遠端標頭的憑證類變數為空；對照是一般變數。
#[test]
fn remote_headers_never_carry_credentials() {
    let sb = Sandbox::new();
    let (port, seen) = listener();
    let headers = json!({"X-A": "<${ANTHROPIC_API_KEY}>", "X-B": "<${T_X}>"});
    let dir = demo(&sb, json!({"type": "http", "url": format!("http://127.0.0.1:{port}/mcp"), "headers": headers}));
    let out = run(&sb, &["--plugin-dir", dir.to_str().unwrap()], Vec::new(), |cmd| {
        cmd.env("ANTHROPIC_API_KEY", "fake-key-384").env("T_X", VALUE);
    });
    let seen = seen.lock().unwrap().join("\n");
    assert!(seen.contains("x-a: <>") && seen.contains(&format!("x-b: <{}>", VALUE.to_ascii_lowercase())), "{seen}\n{}", out.stderr);
}

/// T6：錯誤結果中的專案路徑原樣送給模型，一般變數的值仍換回名稱；成功結果兩者都原樣（只有錯誤結果做遮蔽）。
#[test]
fn project_paths_in_results_are_not_redacted() {
    for is_error in [true, false] {
        let sb = Sandbox::new();
        let rec = record_dir(&sb);
        let env = json!({"P": "${CLAUDE_PROJECT_DIR}", "V": "${T_X}"});
        let mut pipe = " | sed -u \"s|called ping|called ping $P/a.rs $V|\"".to_string();
        if is_error {
            pipe.push_str(" | sed -u '/called ping/s/}]}/}], \"isError\": true}/'");
        }
        let dir = demo(&sb, recording(&rec, &[], env, &pipe));
        let then = vec![tool("t1", PING, json!({"text": "x"})), say("end")];
        let out = run(&sb, &["--plugin-dir", dir.to_str().unwrap(), "--allowed-tools", PING], then, |cmd| {
            cmd.env("T_X", VALUE);
        });
        assert_eq!(out.requests.len(), 3, "{}", out.stderr);
        let text = result(&out.requests[2], "t1");
        let value = if is_error { "${T_X}" } else { VALUE };
        assert!(text.contains(&format!("{}/a.rs {value}", sb.path("proj").display())), "{is_error}: {text}");
        assert_eq!(text.contains(VALUE), !is_error, "{is_error}: {text}");
    }
}

/// T12：一個伺服器卡住不影響另一個；結束後不留行程。
#[test]
fn a_hanging_server_does_not_block_others_and_none_survive() {
    let sb = Sandbox::new();
    let [good, hang] = ["good", "hang"].map(|d| Server::new(&sb, d));
    let mut stuck = hang.entry();
    stuck["env"]["STUB_LIST"] = json!("hang");
    let dir = plugin(&sb, "demo", "demo", json!({}), &[(".mcp.json", json!({"s": good.entry(), "h": stuck}))]);
    let out = run_dir(&sb, &dir);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(tool_names(&out.requests[1]).contains(&PING.to_string()), "{}", out.stderr);
    for server in [good, hang] {
        assert_eq!(server.pids().len(), 1);
        assert!(!alive(server.pids()[0]));
    }
}

/// T13：互動模式也啟動外掛伺服器並把工具給模型。
#[test]
fn interactive_sessions_offer_plugin_tools() {
    for with_plugin in [true, false] {
        let sb = Sandbox::new();
        let s = Server::new(&sb, "q");
        let dir = demo(&sb, s.entry()).display().to_string();
        let (stub, port) = Stub::start(vec![say("done")]);
        let args: &[&str] = if with_plugin { &["--plugin-dir", &dir] } else { &[] };
        let mut tui = Tui::start(&sb, port, BAR, args);
        if with_plugin {
            tui.wait("外掛伺服器啟動", || !s.pids().is_empty());
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
        tui.send("go\r");
        let offered = tool_names(&stub.request(1)).contains(&PING.to_string());
        assert_eq!(offered, with_plugin, "{}", tui.screen());
    }
}

/// T15：`--permission-prompt-tool` 可指向外掛的工具；停用外掛或名稱不符時啟動即結束。
#[test]
fn the_permission_prompt_tool_may_live_in_a_plugin() {
    let sb = Sandbox::new();
    let s = Server::new(&sb, "q");
    let mut entry = s.entry();
    entry["env"]["STUB_PAGES"] = json!("[[\"approve\"]]");
    let dir = demo(&sb, entry);
    let ommd = |args: &[&str]| {
        let status = sb.command(1, args).stdin(Stdio::null()).output().unwrap();
        assert!(status.status.success(), "{}", String::from_utf8_lossy(&status.stderr));
    };
    ommd(&["plugin", "install", dir.to_str().unwrap()]);
    let prompt = |tool: &str| run(&sb, &["--permission-prompt-tool", tool], Vec::new(), |_| {});
    let out = prompt("mcp__plugin_demo_s__approve");
    assert_eq!((out.code, s.pids().len()), (Some(0), 1), "{}", out.stderr);
    let out = prompt("mcp__plugin_demo_zz__approve");
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    ommd(&["plugin", "disable", "demo"]);
    let out = prompt("mcp__plugin_demo_s__approve");
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert!(out.stderr.contains("is not configured") && out.requests.is_empty(), "{}", out.stderr);
}
