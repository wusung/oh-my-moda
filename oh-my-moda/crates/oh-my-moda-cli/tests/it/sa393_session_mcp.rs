//! SA-393 第 2 張：代理是主會話時（`--agent`、設定 `agent`、接回會話），內嵌 MCP 伺服器
//! 在會話開始時啟動、結束時關閉（REQ-332 P8、FR-332-22）。
//!
//! 主會話就是代理 `zt`。每個「沒有啟動」都有只差一個條件、會啟動的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::{Tui, BAR};
use crate::sa381_agent_files::{tool_names, write_file};
use crate::sa393_agent_mcp::{alive, args, say, tool, Case, Place, Server, PING};
use serde_json::{json, Value};

const AGENT: &[&str] = &["--agent", "zt"];

fn has_ping(request: &Value) -> bool {
    tool_names(request).contains(&PING.to_string())
}

/// 把 `server` 以 `name` 寫進 `--mcp-config` 的設定檔，回傳參數。
fn mcp_config(c: &Case, name: &str, server: &Server) -> Vec<String> {
    let path = c.sb.path("mcp.json");
    std::fs::write(&path, json!({"mcpServers": {name: server.entry()}}).to_string()).unwrap();
    args(&["--mcp-config", path.to_str().unwrap()])
}

#[test]
fn the_session_agent_starts_its_servers() {
    for (flags, starts) in [(AGENT, true), (&[], false)] {
        let c = Case::new();
        c.project_agent(&c.field());
        let out = c.run(&args(flags), vec![tool("t1", "read", json!({"path": "none"})), say("end")]);
        assert!(out.ok && out.requests.len() == 2, "{flags:?}：{}", out.stderr);
        assert!(out.requests.iter().all(|r| has_ping(r) == starts), "{flags:?}：{}", out.stderr);
        let pids = c.q.pids();
        assert_eq!(pids.len(), usize::from(starts), "{flags:?}：{}", out.stderr);
        assert!(!pids.iter().any(|p| alive(*p)), "{flags:?}：伺服器還在執行");
    }
}

#[test]
fn calls_still_need_approval() {
    for (flags, calls) in [(&[][..], 0), (&["--allowed-tools", PING][..], 1)] {
        let c = Case::new();
        c.project_agent(&c.field());
        let out = c.run(&args(&[AGENT, flags].concat()), vec![tool("t1", PING, json!({"text": "x"})), say("end")]);
        assert!(out.ok && has_ping(&out.requests[0]), "{flags:?}：{}", out.stderr);
        assert_eq!(c.q.calls(), calls, "{flags:?}：{}", out.stderr);
    }
}

/// 代理自己的伺服器不受 `tools` 限制；`--mcp-config` 的伺服器受限制。
#[test]
fn tools_field_does_not_limit_but_disallowed_does() {
    let rows: [(&str, bool, &[&str]); 5] = [
        ("tools: Read\n", false, &[PING, "read"]),
        ("tools: Read\n", true, &[PING, "read"]),
        ("tools: Read, mcp__other\n", true, &["mcp__other__ping", PING, "read"]),
        ("tools: Read\ndisallowedTools: mcp__q\n", false, &["read"]),
        ("tools: Read\ndisallowedTools: mcp__q__ping\n", false, &["read"]),
    ];
    for (extra, with_other, expected) in rows {
        let c = Case::new();
        c.project_agent(&format!("{extra}{}", c.field()));
        let other = Server::new(&c.sb, "other");
        let flags = if with_other { mcp_config(&c, "other", &other) } else { Vec::new() };
        let out = c.run(&[args(AGENT), flags].concat(), vec![tool("t1", "read", json!({"path": "none"})), say("end")]);
        let case = format!("{extra:?} other={with_other}：{}", out.stderr);
        assert!(out.ok && out.requests.len() == 2, "{case}");
        for request in &out.requests {
            assert_eq!(tool_names(request), expected, "{case}");
        }
        assert_eq!((c.q.pids().len(), other.pids().len()), (1, usize::from(with_other)), "{case}");
    }
}

#[test]
fn main_session_server_wins_on_the_same_name() {
    for name in ["q", "other"] {
        let c = Case::new();
        c.project_agent(&c.field());
        let main = Server::new(&c.sb, "main");
        let out = c.run(&[args(AGENT), mcp_config(&c, name, &main)].concat(), vec![say("end")]);
        let same = name == "q";
        assert!(out.ok && main.pids().len() == 1, "{name}：{}", out.stderr);
        assert_eq!(c.q.pids().len(), usize::from(!same), "{name}：{}", out.stderr);
        assert_eq!(out.stderr.matches("與主會話的伺服器同名").count(), usize::from(same), "{name}：{}", out.stderr);
    }
}

#[test]
fn the_agent_setting_starts_servers_too() {
    for (name, starts) in [("zt", true), ("nosuch", false)] {
        let c = Case::new();
        c.project_agent(&c.field());
        c.sb.settings(json!({"agent": name}));
        let out = c.run(&[], vec![say("end")]);
        assert!(out.ok, "{name}：{}", out.stderr);
        assert_eq!(c.q.pids().len(), usize::from(starts), "{name}：{}", out.stderr);
    }
}

/// 擋下時警告並寫出原因，會話照常完成。
#[test]
fn policy_and_trust_still_apply() {
    let strict: &[&str] = &["--strict-mcp-config"];
    // 代理位置、旗標、拒絕清單、受信任的資料夾、擋下的原因
    let rows: [(Place, &[&str], &str, &str, Option<&str>); 7] = [
        (Place::User, &[], "", "", None),
        (Place::User, strict, "", "", Some("q 不會啟動：--strict-mcp-config")),
        (Place::Flag, strict, "", "", None),
        (Place::Flag, &[], "q", "", Some("q 不會啟動：MCP 政策")),
        (Place::Flag, &["--bare"], "", "", Some("q 不會啟動：--bare")),
        (Place::Project, &[], "", "", Some("q 已略過")),
        (Place::Project, &[], "", "proj", None),
    ];
    for (place, extra, denied, trusted, blocked) in rows {
        let c = Case::new();
        if !denied.is_empty() {
            c.sb.settings(json!({"deniedMcpServers": [{"serverName": denied}]}));
        }
        if !trusted.is_empty() {
            c.trust(&c.sb.path(trusted));
        }
        let flags = [args(AGENT), c.place(place), args(extra)].concat();
        let out = c.run_with(&flags, vec![say("end")], |cmd| {
            cmd.env_remove("OMMD_TRUST_WORKSPACE");
        });
        let case = format!("{place:?} {extra:?} 拒絕 {denied:?} 信任 {trusted:?}：{}", out.stderr);
        assert!(out.ok && out.requests.len() == 1, "{case}");
        assert_eq!(c.q.pids().len(), usize::from(blocked.is_none()), "{case}");
        let warning = format!("的內嵌 MCP 伺服器 {}", blocked.unwrap_or_default());
        assert_eq!(out.stderr.contains(&warning), blocked.is_some(), "{case}");
    }
}

#[test]
fn an_unknown_reference_only_warns() {
    let c = Case::new();
    c.project_agent("mcpServers:\n  - nosuch\n");
    let out = c.run(&args(AGENT), vec![say("end")]);
    assert!(out.ok && out.requests.len() == 1, "{}", out.stderr);
    assert_eq!(out.stderr.matches("MCP 伺服器 nosuch：主會話沒有設定").count(), 1, "{}", out.stderr);
}

/// 主會話再委派的子代理沿用同一個伺服器，並受自己的 `tools` 限制。
#[test]
fn delegated_agents_follow_their_own_tools() {
    for (tools, offered) in [("tools: Read\n", false), ("", true)] {
        let c = Case::new();
        c.project_agent(&c.field());
        let helper = format!("---\nname: helper\ndescription: h\n{tools}---\n\nMARK-HELPER\n");
        write_file(&c.sb.path("proj/.claude/agents/helper.md"), &helper);
        let delegate = tool("h1", "Agent", json!({"description": "d", "prompt": "p", "subagent_type": "helper"}));
        let out = c.run(&args(AGENT), vec![delegate, say("SUB"), say("end")]);
        assert!(out.ok && out.requests.len() == 3, "{tools:?}：{}", out.stderr);
        assert!(out.requests[1].to_string().contains("MARK-HELPER"), "{tools:?}：{:#}", out.requests[1]);
        assert_eq!(has_ping(&out.requests[1]), offered, "{tools:?}：{}", out.stderr);
        assert!(has_ping(&out.requests[0]) && has_ping(&out.requests[2]), "{tools:?}：{}", out.stderr);
        assert_eq!(c.q.pids().len(), 1, "{tools:?}：{}", out.stderr);
    }
}

#[test]
fn a_resumed_session_starts_them_again() {
    for (flags, started) in [(AGENT, 2), (&[], 0)] {
        let c = Case::new();
        c.project_agent(&c.field());
        let id = uuid::Uuid::new_v4().to_string();
        let first = c.run(&args(&[&["--session-id", &id], flags].concat()), vec![say("end")]);
        assert!(first.ok, "{flags:?}：{}", first.stderr);
        let second = c.run(&args(&["--resume", &id]), vec![say("end")]);
        assert!(second.ok, "{flags:?}：{}", second.stderr);
        let pids = c.q.pids();
        assert_eq!(pids.len(), started, "{flags:?}：{}{}", first.stderr, second.stderr);
        assert!(!pids.iter().any(|p| alive(*p)), "{flags:?}：伺服器還在執行");
    }
}

#[test]
fn the_interactive_session_offers_them() {
    let c = Case::new();
    c.project_agent(&format!("tools: Read\n{}", c.field()));
    let (stub, port) = Stub::start(vec![say("first"), say("second")]);
    let mut tui = Tui::start(&c.sb, port, BAR, AGENT);
    tui.wait("伺服器已連線", || c.q.read("log").contains("tools/list"));
    // 互動模式不等 MCP 連線，工具在下一次請求才一定出現。
    tui.send("one\r");
    tui.wait("第一個回合完成", || tui.screen().contains(" · done "));
    tui.send("two\r");
    assert_eq!(tool_names(&stub.request(2)), [PING, "read"]);
    let pids = c.q.pids();
    assert!(pids.len() == 1 && alive(pids[0]), "會話進行中，伺服器應在執行：{pids:?}");
    tui.wait("第二個回合完成", || tui.screen().matches(" · done ").count() >= 2);
    tui.send("/exit\r");
    tui.wait_exit();
    tui.wait("伺服器結束", || !alive(pids[0]));
}
