//! SA-384（REQ-333 第 1 批）：外掛 MCP 伺服器的政策、停用、信任、告知與重複判定。
//! 每個「沒有啟動」都有只差一個條件、會啟動的對照。
#![cfg(target_os = "linux")]

use crate::d114_support::pty::Pty;
use crate::d114_support::{Sandbox as Trust, DIALOG};
use crate::d217_support::Sandbox;
use crate::sa381_agent_files::{agent_file, is_sub, tool_names, write_file};
use crate::sa384_plugin_mcp::{demo, listener, plugin, run, Out, PING};
use crate::sa393_agent_mcp::{delegate, say, tool, Server};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

/// `~/.ommd.json`：本專案停用 `names`。
fn disable(sb: &Sandbox, names: &[&str]) {
    let project = sb.path("proj").to_str().unwrap().to_string();
    let state = json!({"projects": {project: {"disabledMcpServers": names}}});
    write_file(&sb.path("home/.ommd.json"), &state.to_string());
}

/// 外掛 `demo` 的伺服器在指定的政策與停用清單下有沒有啟動。
fn started(managed: Value, disabled: &[&str], args: &[&str]) -> (bool, Out) {
    let sb = Sandbox::new();
    let s = Server::new(&sb, "q");
    let dir = demo(&sb, s.entry()).display().to_string();
    write_file(&sb.path("managed.json"), &managed.to_string());
    disable(&sb, disabled);
    let out = run(&sb, &[&["--plugin-dir", dir.as_str()], args].concat(), Vec::new(), |cmd| {
        cmd.env("OMMD_API_KEY", "fake-key-384");
    });
    (!s.pids().is_empty(), out)
}

/// T7：黑名單、白名單與停用清單。
#[test]
fn policies_and_the_disabled_list_stop_plugin_servers() {
    let entry = Server::new(&Sandbox::new(), "x").entry();
    let command: Vec<Value> = std::iter::once(entry["command"].clone()).chain(entry["args"].as_array().unwrap().clone()).collect();
    let rows = [
        (json!({"deniedMcpServers": [{"serverName": "plugin:demo:s"}]}), &[][..], false),
        (json!({"deniedMcpServers": [{"serverName": "s"}]}), &[][..], true),
        (json!({"deniedMcpServers": [{"serverCommand": command}]}), &[][..], false),
        (json!({"allowedMcpServers": [{"serverName": "other"}]}), &[][..], false),
        (json!({"allowedMcpServers": [{"serverName": "plugin:demo:s"}]}), &[][..], true),
        (json!({}), &["plugin:demo:s"][..], false),
        (json!({}), &["plugin:demo:other"][..], true),
    ];
    for (managed, disabled, expected) in rows {
        let (ran, out) = started(managed.clone(), disabled, &[]);
        assert_eq!(out.code, Some(0), "{managed} {disabled:?}：{}", out.stderr);
        assert_eq!(ran, expected, "{managed} {disabled:?}：{}", out.stderr);
    }
}

/// T7：允許清單寫完整名稱時，另一個外掛的同鍵伺服器不載入；對照是沒有允許清單時兩個都載入。
#[test]
fn the_allowlist_tells_plugins_apart() {
    for (managed, expected) in [(json!({"allowedMcpServers": [{"serverName": "plugin:demo:s"}]}), [1, 0]), (json!({}), [1, 1])] {
        let sb = Sandbox::new();
        let [mine, theirs] = ["m", "t"].map(|d| Server::new(&sb, d));
        let dirs = [("demo", mine.entry()), ("other", theirs.entry())].map(|(name, entry)| {
            plugin(&sb, name, name, json!({}), &[(".mcp.json", json!({"s": entry}))]).display().to_string()
        });
        install(&sb, &dirs);
        write_file(&sb.path("managed.json"), &managed.to_string());
        let out = run(&sb, &[], Vec::new(), |_| {});
        assert_eq!([mine.pids().len(), theirs.pids().len()], expected, "{managed}：{}", out.stderr);
    }
}

/// T7：allow／deny 規則以完整名稱比對；deny 只是不列工具。
#[test]
fn permission_rules_use_the_full_tool_name() {
    for (flag, rule, listed, calls) in [
        ("--allowed-tools", "mcp__plugin_demo_s", true, 1),
        ("--allowed-tools", "mcp__s__ping", true, 0),
        ("--disallowed-tools", "mcp__plugin_demo_s", false, 0),
    ] {
        let sb = Sandbox::new();
        let s = Server::new(&sb, "q");
        let dir = demo(&sb, s.entry()).display().to_string();
        let then = vec![tool("t1", PING, json!({"text": "x"})), say("end")];
        let out = run(&sb, &["--plugin-dir", &dir, flag, rule], then, |_| {});
        assert_eq!(s.pids().len(), 1, "{rule}：{}", out.stderr);
        assert_eq!(tool_names(&out.requests[1]).contains(&PING.to_string()), listed, "{rule}");
        assert_eq!(s.calls(), calls, "{rule}：{}", out.stderr);
    }
}

/// T8：strict、bare、safe mode 與損毀的 managed 設定。
#[test]
fn restricted_modes_do_not_start_plugin_servers() {
    for (managed, args, expected) in [
        ("{}", &[][..], true),
        ("{}", &["--strict-mcp-config"][..], false),
        ("{}", &["--bare"][..], false),
        ("{}", &["--safe-mode"][..], false),
    ] {
        let sb = Sandbox::new();
        let s = Server::new(&sb, "q");
        let dir = demo(&sb, s.entry()).display().to_string();
        write_file(&sb.path("managed.json"), managed);
        let out = run(&sb, &[&["--plugin-dir", dir.as_str()], args].concat(), Vec::new(), |cmd| {
            cmd.env("OMMD_API_KEY", "fake-key-384");
        });
        assert_eq!((out.code, out.requests.len()), (Some(0), 2), "{args:?}：{}", out.stderr);
        assert_eq!(!s.pids().is_empty(), expected, "{managed} {args:?}：{}", out.stderr);
    }

    // 損毀的 managed 設定中止啟動（D-414）：結束碼 1、不建立對話，外掛伺服器不啟動。
    let sb = Sandbox::new();
    let s = Server::new(&sb, "q");
    let dir = demo(&sb, s.entry()).display().to_string();
    write_file(&sb.path("managed.json"), r#"{"deniedMcpServers":["#);
    let out = run(&sb, &["--plugin-dir", dir.as_str()], Vec::new(), |cmd| {
        cmd.env("OMMD_API_KEY", "fake-key-384");
    });
    assert_eq!(out.code, Some(1), "{}", out.stderr);
    assert!(out.requests.is_empty(), "{}", out.stderr);
    assert!(out.stderr.contains("未啟動：managed 設定"), "{}", out.stderr);
    assert!(s.pids().is_empty(), "{}", out.stderr);
}

/// T9：互動模式未信任時不啟動；信任後啟動。
#[test]
fn untrusted_folders_start_nothing_until_trusted() {
    let sb = Trust::new();
    sb.repo("proj");
    let records = Sandbox::new();
    let s = Server::new(&records, "q");
    let dir = sb.path("plugins/demo");
    write_file(&dir.join(".claude-plugin/plugin.json"), r#"{"name":"demo"}"#);
    write_file(&dir.join(".mcp.json"), &json!({"s": s.entry()}).to_string());
    let dir = dir.display().to_string();
    let mut pty = Pty::start(&sb, &["--plugin-dir", &dir]);
    pty.wait_dialog(DIALOG);
    std::thread::sleep(Duration::from_secs(5));
    assert!(pty.running() && s.pids().is_empty(), "{}", pty.text());
    drop(pty);

    sb.trust(&["proj"]);
    let mut pty = Pty::start(&sb, &["--plugin-dir", &dir]);
    pty.wait_until("外掛伺服器啟動", |_| !s.pids().is_empty());
}

/// 安裝外掛 `demo`；伺服器啟動時把登錄檔複製到紀錄目錄。
fn installed(sb: &Sandbox) -> (Server, std::path::PathBuf) {
    let s = Server::new(sb, "q");
    let mut entry = s.entry();
    let script = entry["args"][1].as_str().unwrap().to_string();
    entry["args"][1] = json!(format!("cp \"$HOME/.ommd/plugins/registry.json\" \"$Q_DIR/registry\"; {script}"));
    let dir = demo(sb, entry);
    let out = sb.command(1, &["plugin", "install", dir.to_str().unwrap()]).stdin(Stdio::null()).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    (s, sb.path("home/.ommd/plugins/registry.json"))
}

fn notified(path: &Path) -> bool {
    let value: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_default()).unwrap_or_default();
    value["plugins"][0]["mcp_notified"] == json!(true)
}

/// T10：先告知並寫回，伺服器才啟動；只告知一次。strict 時不告知也不寫回。
#[test]
fn installed_plugins_are_announced_once_before_their_servers_start() {
    let sb = Sandbox::new();
    let (s, registry) = installed(&sb);
    let strict = run(&sb, &["--strict-mcp-config"], Vec::new(), |_| {});
    assert!(!strict.stderr.contains("附有 MCP 伺服器") && !notified(&registry) && s.pids().is_empty(), "{}", strict.stderr);

    let first = run(&sb, &[], Vec::new(), |_| {});
    assert_eq!(first.stderr.matches("附有 MCP 伺服器").count(), 1, "{}", first.stderr);
    assert!(first.stderr.contains("停用：ommd plugin disable demo"), "{}", first.stderr);
    assert!(notified(&sb.path("q/registry")), "伺服器啟動時登錄檔須已標記");

    let second = run(&sb, &[], Vec::new(), |_| {});
    assert!(!second.stderr.contains("附有 MCP 伺服器") && notified(&registry), "{}", second.stderr);
    assert_eq!(s.pids().len(), 2);
}

/// 安裝這些外掛目錄；`--plugin-dir` 只能給一次，兩個外掛的情境用安裝的。
fn install(sb: &Sandbox, dirs: &[String]) {
    for dir in dirs {
        let out = sb.command(1, &["plugin", "install", dir]).stdin(Stdio::null()).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
}

/// T11 第 1 組：兩個外掛完全相同只啟動一次；只改一個 `env` 值則兩次。
#[test]
fn plugins_deduplicate_only_when_env_also_matches() {
    for (changed, expected) in [(false, 1), (true, 2)] {
        let sb = Sandbox::new();
        let s = Server::new(&sb, "q");
        let mut other = s.entry();
        if changed {
            other["env"]["Q_SECRET"] = json!("changed");
        }
        let dirs = [("one", s.entry()), ("two", other)].map(|(name, entry)| {
            plugin(&sb, name, name, json!({}), &[(".mcp.json", json!({"s": entry}))]).display().to_string()
        });
        install(&sb, &dirs);
        let out = run(&sb, &[], Vec::new(), |_| {});
        assert_eq!(s.pids().len(), expected, "{}", out.stderr);
    }
}

/// T11 第 2 組與 T16：使用者的伺服器與外掛只有 `env` 不同時只啟動使用者的；停用後啟動外掛的。
#[test]
fn a_user_server_shadows_the_plugin_server_unless_disabled() {
    for (disabled, expected) in [(&[][..], [1, 0]), (&["u"][..], [0, 1])] {
        let sb = Sandbox::new();
        let [user, mine] = ["u", "p"].map(|d| Server::new(&sb, d));
        let config = sb.path("user.json");
        write_file(&config, &json!({"mcpServers": {"u": user.entry()}}).to_string());
        disable(&sb, disabled);
        let dir = demo(&sb, mine.entry()).display().to_string();
        let out = run(&sb, &["--plugin-dir", &dir, "--mcp-config", config.to_str().unwrap()], Vec::new(), |_| {});
        assert_eq!([user.pids().len(), mine.pids().len()], expected, "{disabled:?}：{}", out.stderr);
    }
}

/// T11 第 3 組：遠端網址相同、標頭不同只連一個；網址差一個字元連兩個。
#[test]
fn remote_servers_deduplicate_by_url_only() {
    for (second, expected) in [("mcp", 1), ("mcq", 2)] {
        let sb = Sandbox::new();
        let (port, seen) = listener();
        let dirs = [("one", "mcp"), ("two", second)].map(|(name, path)| {
            let entry = json!({"type": "http", "url": format!("http://127.0.0.1:{port}/{path}"), "headers": {"X-P": name}});
            plugin(&sb, name, name, json!({}), &[(".mcp.json", json!({"s": entry}))]).display().to_string()
        });
        install(&sb, &dirs);
        let out = run(&sb, &[], Vec::new(), |_| {});
        let from: BTreeSet<&str> = seen.lock().unwrap().iter().filter_map(|r| ["one", "two"].into_iter().find(|p| r.contains(&format!("x-p: {p}")))).collect();
        assert_eq!(from.len(), expected, "{}", out.stderr);
    }
}

/// T14：hook matcher 與代理的 `tools` 用完整名稱。
#[test]
fn hooks_and_agents_use_the_full_tool_name() {
    for (matcher, fires) in [(PING, true), ("mcp__s__ping", false)] {
        let sb = Sandbox::new();
        let s = Server::new(&sb, "q");
        let dir = demo(&sb, s.entry()).display().to_string();
        let hook = json!({"matcher": matcher, "hooks": [{"type": "command", "command": "touch hooked"}]});
        sb.settings(json!({"hooks": {"PreToolUse": [hook]}}));
        let then = vec![tool("t1", PING, json!({"text": "x"})), say("end")];
        let out = run(&sb, &["--plugin-dir", &dir, "--allowed-tools", PING], then, |_| {});
        assert_eq!(s.calls(), 1, "{}", out.stderr);
        assert_eq!(sb.ran("hooked"), fires, "{matcher}：{}", out.stderr);
    }
    let sb = Sandbox::new();
    let s = Server::new(&sb, "q");
    let dir = demo(&sb, s.entry()).display().to_string();
    write_file(&sb.path("proj/.claude/agents/zt.md"), &agent_file("zt", "Zt test agent", &format!("tools: {PING}\n")));
    let out = run(&sb, &["--plugin-dir", &dir], vec![delegate("a1"), say("SUB"), say("end")], |_| {});
    let sub = out.requests.iter().find(|r| is_sub(r)).expect("子代理請求");
    assert_eq!(tool_names(sub), [PING.to_string()], "{}", out.stderr);
}
