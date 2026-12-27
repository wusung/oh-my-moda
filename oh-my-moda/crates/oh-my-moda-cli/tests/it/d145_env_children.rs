//! D-145（REQ-297 FR-297-05、AC-297-05、06）：子程序收到設定檔的 `env`，但收不到金鑰變數。
#![cfg(unix)]

#[path = "common/pty.rs"]
mod pty;

use crate::d145_support::{print, read_env, sandbox, set, Env, Layer, Sandbox, CALL_BASH, LAYERS};
use oh_my_moda_config::env::SENSITIVE_ENV_VARS;
use serde_json::{json, Map, Value};
use std::io::Read;
use std::time::{Duration, Instant};
use crate::d145_support;

const FAKE_MCP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");
const MARK: &str = "FAKE-D145-CHILD";

fn fake(name: &str) -> String {
    format!("{MARK}-{name}")
}

/// 設定檔的 `env`：`T_X`、`HOME` 以外的一般變數，以及 D-116 清單內的全部變數。
fn env_with_keys() -> Value {
    let mut env: Map<String, Value> = SENSITIVE_ENV_VARS.iter().map(|k| (k.to_string(), json!(fake(k)))).collect();
    env.insert("T_X".into(), json!("set"));
    env.insert("OMMD_REMOTE_BIND".into(), json!("127.0.0.1:0"));
    Value::Object(env)
}

/// 把環境寫到 `<label>.env` 的命令；先寫暫存檔再改名，輪詢者不會讀到一半。
fn dump(sb: &Sandbox, label: &str) -> String {
    let file = sb.path(&format!("{label}.env")).display().to_string();
    format!("env -0 > '{file}.tmp'; mv '{file}.tmp' '{file}'")
}

fn take(sb: &Sandbox, label: &str) -> Env {
    let file = sb.path(&format!("{label}.env"));
    let bytes = std::fs::read(&file).unwrap_or_else(|_| panic!("{label} 沒有執行"));
    std::fs::remove_file(&file).unwrap(); // 不列入外洩掃描
    read_env(&bytes)
}

#[track_caller]
fn assert_child(env: &Env, label: &str) {
    assert_eq!(env.get("T_X").map(String::as_str), Some("set"), "{label}");
    for key in SENSITIVE_ENV_VARS {
        assert!(!env.contains_key(*key), "{label} 看得到 {key}");
    }
    assert!(env.values().all(|v| !v.contains(MARK)), "{label}");
}

/// Bash、`PreToolUse`、`Stop`、stdio MCP 在同一個會話；模型請求使用設定檔的金鑰。
/// AC-297-05 的 `SessionStart` 事件 ommd 尚未支援，以同一條執行路徑的 `Stop` 代替。
#[test]
fn session_children() {
    for layer in LAYERS {
        let sb = sandbox().without("OMMD_AUTH_TOKEN").with("T_X", "shell");
        set(&sb, layer, env_with_keys());
        let hook = |label: &str| json!([{"hooks": [{"type": "command", "command": dump(&sb, label)}]}]);
        let hooks = json!({"PreToolUse": hook("pre"), "Stop": hook("stop")});
        // 每一層的檔案都可以再有其他設定；hook 放在同一個檔。
        sb.write(layer.file(), &json!({"env": env_with_keys(), "hooks": hooks}));
        let start = format!("{}; exec python3 -I '{FAKE_MCP}'", dump(&sb, "mcp"));
        sb.write("mcp.json", &json!({"mcpServers": {"t": {"command": "sh", "args": ["-c", start]}}}));
        let mcp = sb.path("mcp.json").display().to_string();
        let out = print(&sb, &["--permission-mode", "bypassPermissions", "--mcp-config", &mcp], CALL_BASH);
        for label in ["bash", "pre", "stop", "mcp"] {
            assert_child(&take(&sb, label), &format!("{layer:?} {label}"));
        }
        sb.assert_only_key(&fake("OMMD_AUTH_TOKEN"), &out);
        sb.assert_not_printed(MARK, &out);
    }
}

/// MCP 伺服器自己的 `env` 優先於設定檔的 `env`，金鑰變數明寫者照給。
#[test]
fn an_mcp_server_keeps_its_own_env() {
    let sb = sandbox();
    set(&sb, Layer::Ommd, env_with_keys());
    let start = format!("{}; exec python3 -I '{FAKE_MCP}'", dump(&sb, "mcp"));
    let own = json!({"T_X": "own", "MODA_API_KEY": "own-key"});
    sb.write("mcp.json", &json!({"mcpServers": {"t": {"command": "sh", "args": ["-c", start], "env": own}}}));
    let mcp = sb.path("mcp.json").display().to_string();
    print(&sb, &["--mcp-config", &mcp], "hi");
    let env = take(&sb, "mcp");
    assert_eq!((env.get("T_X").unwrap().as_str(), env.get("MODA_API_KEY").unwrap().as_str()), ("own", "own-key"));
    assert!(!env.contains_key("OMMD_AUTH_TOKEN"));
}

/// `mcp list` 的健康檢查。
#[test]
fn mcp_health_check() {
    let sb = sandbox();
    set(&sb, Layer::Ommd, env_with_keys());
    let server = json!({"type": "stdio", "command": "sh", "args": ["-c", dump(&sb, "health")], "approved": true});
    sb.write("home/.claude.json", &json!({"mcpServers": {"t": server}}));
    let out = sb.run(&["mcp", "list"]);
    assert_child(&take(&sb, "health"), "健康檢查");
    sb.assert_not_printed(MARK, &out);
}

#[test]
fn plugin_install_command() {
    let sb = sandbox();
    set(&sb, Layer::Ommd, env_with_keys());
    let plugin = sb.path("d145-plugin");
    std::fs::create_dir_all(&plugin).unwrap();
    let skill = format!("---\nname: d145-plugin\ndescription: d145\ninstall: {}\n---\nbody\n", dump(&sb, "plugin"));
    std::fs::write(plugin.join("SKILL.md"), skill).unwrap();
    let out = sb.run(&["plugin", "install", "--json", plugin.to_str().unwrap()]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_child(&take(&sb, "plugin"), "外掛安裝命令");
    sb.assert_not_printed(MARK, &out);
}

#[test]
fn status_line() {
    let sb = sandbox();
    let line = json!({"type": "command", "command": dump(&sb, "status")});
    sb.write(Layer::Ommd.file(), &json!({"env": env_with_keys(), "statusLine": line}));
    let (master, slave) = pty::open(Some((100, 30)));
    let _child = pty::spawn(sb.command(&["--interactive"]), &slave); // 丟棄時終止並回收
    drop(slave);
    let mut reader = master.try_clone().unwrap();
    let screen = std::thread::spawn(move || {
        let (mut all, mut buf) = (Vec::new(), [0u8; 4096]);
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            all.extend_from_slice(&buf[..n]);
        }
        String::from_utf8_lossy(&all).into_owned()
    });
    let deadline = Instant::now() + Duration::from_secs(60);
    while !sb.path("status.env").exists() {
        assert!(Instant::now() < deadline, "statusLine 沒有執行");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_child(&take(&sb, "status"), "statusLine");
    drop(_child);
    assert!(!screen.join().unwrap().contains(MARK));
}
