//! D-359（REQ-021 FR-021-06）：裸模式只啟動 `--mcp-config` 指定的 MCP 伺服器。
//! 「有沒有啟動」看伺服器留下的 `pids`。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use crate::sa381_agent_files::write_file;
use crate::sa393_agent_mcp::{say, tool, Server};
use serde_json::json;
use std::process::Stdio;

#[test]
fn bare_starts_only_the_servers_named_on_the_command_line() {
    for (args, envs, configured) in [
        (&[][..], &[][..], 1),
        (&["--bare"][..], &[][..], 0),
        (&[][..], &[("OMMD_SIMPLE", "1")][..], 0),
        (&[][..], &[("CLAUDE_CODE_SIMPLE", "1")][..], 0),
    ] {
        let sb = Sandbox::new();
        let [user, project, flag] = ["u", "p", "c"].map(|d| Server::new(&sb, d));
        let add = sb.command(1, &["mcp", "add-json", "-s", "user", "u", &user.entry().to_string()]).stdin(Stdio::null()).output().unwrap();
        assert!(add.status.success(), "{}", String::from_utf8_lossy(&add.stderr));
        write_file(&sb.path("proj/.mcp.json"), &json!({"mcpServers": {"p": project.entry()}}).to_string());
        sb.settings(json!({"enabledMcpjsonServers": ["p"]}));
        let config = sb.path("flag.json");
        write_file(&config, &json!({"mcpServers": {"c": flag.entry()}}).to_string());

        let (_stub, port) = Stub::start(vec![tool("w", "bash", json!({"command": "sleep 3"})), say("end")]);
        let mut cmd = sb.command(port, &["-p", "go", "--allowed-tools", "Bash(sleep 3)", "--mcp-config", config.to_str().unwrap()]);
        cmd.args(args).envs(envs.iter().copied()).stdin(Stdio::null());
        let out = cmd.output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{stderr}");
        let started = [&user, &project, &flag].map(|s| s.pids().len());
        assert_eq!(started, [configured, configured, 1], "{args:?} {envs:?}：{stderr}");
    }
}
