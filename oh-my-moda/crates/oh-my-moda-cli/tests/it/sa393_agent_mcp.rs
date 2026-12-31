//! SA-393：代理定義的內嵌 MCP 伺服器在子代理執行期間啟動，結束後關閉（REQ-332 第 3 段）。
//!
//! 每次啟動都會在伺服器自己的目錄留下行程編號（`pids`）、環境變數（`env`）與收到的請求（`log`）。
//! 每個「沒有啟動」都有只差一個條件、會啟動的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{message_start, result, text, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR, ESC};
use crate::sa381_agent_files::{agent_file, is_sub, tool_names, write_file, SENTINEL};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");
pub(crate) const PING: &str = "mcp__q__ping";
/// 伺服器設定中的假金鑰，任何警告都不可印出。
const SECRET: &str = "S393-SECRET-VALUE";

/// 一個假伺服器的紀錄目錄。
pub(crate) struct Server(PathBuf);

impl Server {
    pub(crate) fn new(sb: &Sandbox, dir: &str) -> Self {
        let dir = sb.path(dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub(crate) fn entry(&self) -> Value {
        let script = r#"echo $$ >> "$Q_DIR/pids"; env > "$Q_DIR/env"; exec python3 -I "$Q_STUB""#;
        json!({"command": "sh", "args": ["-c", script], "env": {
            "Q_DIR": self.0, "Q_STUB": STUB, "Q_SECRET": SECRET,
            "STUB_PAGES": "[[\"ping\"]]", "STUB_LOG": self.0.join("log"),
        }})
    }

    pub(crate) fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.join(file)).unwrap_or_default()
    }

    /// 每次啟動的行程編號。
    pub(crate) fn pids(&self) -> Vec<u32> {
        self.read("pids").lines().map(|l| l.trim().parse().unwrap()).collect()
    }

    pub(crate) fn calls(&self) -> usize {
        self.read("log").matches("\"tools/call\"").count()
    }
}

/// 行程是否還在執行；已結束但還沒被回收的不算。
pub(crate) fn alive(pid: u32) -> bool {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    stat.rsplit(')').next().is_some_and(|rest| !rest.trim().is_empty() && !rest.trim_start().starts_with('Z'))
}

/// 代理定義放在哪裡。
#[derive(Clone, Copy, Debug)]
pub(crate) enum Place {
    Project,
    User,
    AddDir,
    Flag,
}

pub(crate) struct Case {
    pub(crate) sb: Sandbox,
    pub(crate) q: Server,
}

pub(crate) struct Out {
    pub(crate) ok: bool,
    pub(crate) stderr: String,
    pub(crate) requests: Vec<Value>,
}

impl Out {
    pub(crate) fn subs(&self) -> Vec<&Value> {
        self.requests.iter().filter(|r| is_sub(r)).collect()
    }
}

impl Case {
    pub(crate) fn new() -> Self {
        let sb = Sandbox::new();
        let q = Server::new(&sb, "q");
        Self { sb, q }
    }

    /// 代理檔的 `mcpServers`：內嵌一個伺服器 `q`。
    pub(crate) fn field(&self) -> String {
        format!("mcpServers:\n  - q: {}\n", self.q.entry())
    }

    pub(crate) fn project_agent(&self, extra: &str) {
        write_file(&self.sb.path("proj/.claude/agents/zt.md"), &agent_file("zt", "Zt test agent", extra));
    }

    /// 把內嵌 `q` 的代理放在 `place`，回傳需要的參數。
    pub(crate) fn place(&self, place: Place) -> Vec<String> {
        let file = agent_file("zt", "Zt test agent", &self.field());
        let write = |dir: &str| write_file(&self.sb.path(dir).join(".claude/agents/zt.md"), &file);
        match place {
            Place::Project => write("proj"),
            Place::User => write("home"),
            Place::AddDir => {
                std::fs::create_dir_all(self.sb.path("extra")).unwrap();
                write("extra");
                return vec!["--add-dir".into(), self.sb.path("extra").to_str().unwrap().into()];
            }
            Place::Flag => {
                let agents = json!({"zt": {"description": "d", "prompt": SENTINEL, "mcpServers": [{"q": self.q.entry()}]}});
                return vec!["--agents".into(), agents.to_string()];
            }
        }
        Vec::new()
    }

    pub(crate) fn trust(&self, dir: &Path) {
        write_file(&self.sb.path("home/.config/ommd/trusted-folders"), &format!("{}\n", dir.display()));
    }

    pub(crate) fn command(&self, port: u16, args: &[String]) -> Command {
        let mut cmd = self.sb.command(port, &["-p", "go"]);
        cmd.args(args).stdin(Stdio::null());
        cmd
    }

    /// `ommd -p`；`setup` 可調整環境變數。
    pub(crate) fn run_with(&self, args: &[String], replies: Vec<Reply>, setup: impl FnOnce(&mut Command)) -> Out {
        let (stub, port) = Stub::start(replies);
        let mut cmd = self.command(port, args);
        setup(&mut cmd);
        let out = cmd.output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!stderr.contains(SECRET), "警告不可印出設定內容：{stderr}");
        let requests = (1..=stub.received()).map(|n| stub.request(n)).collect();
        Out { ok: out.status.success(), stderr, requests }
    }

    pub(crate) fn run(&self, args: &[String], replies: Vec<Reply>) -> Out {
        self.run_with(args, replies, |_| {})
    }
}

pub(crate) fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

pub(crate) fn tool(id: &str, name: &str, input: Value) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": id, "name": name, "input": input})])
}

pub(crate) fn delegate(id: &str) -> Reply {
    tool(id, "Agent", json!({"description": id, "prompt": format!("task {id}"), "subagent_type": "zt"}))
}

pub(crate) fn say(t: &str) -> Reply {
    Reply::Json(vec![text(t)])
}

/// 委派一次，子代理直接回答。
pub(crate) fn once() -> Vec<Reply> {
    vec![delegate("a1"), say("SUB"), say("end")]
}

/// 委派一次，子代理呼叫 `q` 的工具。
pub(crate) fn once_with_ping() -> Vec<Reply> {
    vec![delegate("a1"), tool("t1", PING, json!({"text": "x"})), say("SUB"), say("end")]
}

/// P1：工具只給子代理；呼叫仍須核准。
#[test]
fn tools_go_to_the_agent_only_and_need_approval() {
    for allowed in [false, true] {
        let c = Case::new();
        c.project_agent(&c.field());
        let flags = if allowed { args(&["--allowed-tools", PING]) } else { Vec::new() };
        let out = c.run(&flags, once_with_ping());
        assert!(out.ok && out.requests.len() == 4, "{}", out.stderr);
        for request in &out.requests {
            let offered = tool_names(request).contains(&PING.to_string());
            assert_eq!(offered, is_sub(request), "只有子代理有 {PING}：{}", out.stderr);
        }
        assert_eq!(out.subs().len(), 2, "{}", out.stderr);
        assert_eq!(c.q.calls(), usize::from(allowed), "核准={allowed}：{}", out.stderr);
        assert_eq!(result(&out.requests[2], "t1").contains("called ping"), allowed, "{:#}", out.requests[2]);
    }
}

/// P2：內嵌伺服器的工具不受 `tools` 限制，但 `disallowedTools` 有效。
#[test]
fn tools_field_does_not_limit_but_disallowed_does() {
    let rows: [(&str, &[&str]); 4] = [
        ("tools: Read\n", &[PING, "read"]),
        ("tools: Read\ndisallowedTools: mcp__other\n", &[PING, "read"]),
        ("tools: Read\ndisallowedTools: mcp__q\n", &["read"]),
        ("tools: Read\ndisallowedTools: mcp__q__ping\n", &["read"]),
    ];
    for (extra, expected) in rows {
        let c = Case::new();
        c.project_agent(&format!("{extra}{}", c.field()));
        let out = c.run(&[], once());
        assert!(out.ok && out.subs().len() == 1, "{extra}：{}", out.stderr);
        assert_eq!(tool_names(out.subs()[0]), expected, "{extra}：{}", out.stderr);
        assert_eq!(c.q.pids().len(), 1, "{extra}：{}", out.stderr);
    }
}

/// 全部工具都被禁用：不執行代理，已啟動的伺服器也關閉。對照：留下 `ping` 就會執行。
#[test]
fn zero_tools_is_refused() {
    for (disallowed, runs) in [("Read, mcp__q", false), ("Read", true)] {
        let c = Case::new();
        c.project_agent(&format!("tools: Read\ndisallowedTools: {disallowed}\n{}", c.field()));
        let out = c.run(&[], once());
        assert_eq!(out.subs().len(), usize::from(runs), "{disallowed}：{}", out.stderr);
        assert_eq!(result(&out.requests[if runs { 2 } else { 1 }], "a1").contains("zero tools"), !runs, "{disallowed}");
        assert!(c.q.pids().len() == 1 && !alive(c.q.pids()[0]), "{disallowed}：{:?}", c.q.pids());
    }
}

/// 代理成功或失敗，主會話繼續之前伺服器都已關閉；每次委派啟動新的行程。
#[test]
fn server_is_closed_before_the_main_session_continues() {
    for first in [say("SUB"), Reply::Refused] {
        let refused = matches!(first, Reply::Refused);
        let c = Case::new();
        c.project_agent(&c.field());
        let replies = vec![delegate("a1"), first, delegate("a2"), say("SUB"), Reply::Stall(vec![message_start()])];
        let (stub, port) = Stub::start(replies);
        let mut child = c.command(port, &[]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        // 第 5 個請求沒有回覆，ommd 仍在執行，行程不會是因為 ommd 結束才消失。
        let last = stub.request(5);
        let pids = c.q.pids();
        let closed = pids.iter().all(|p| !alive(*p));
        let running = child.try_wait().unwrap().is_none();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(running, "ommd 應仍在等回覆");
        assert!(pids.len() == 2 && pids[0] != pids[1], "失敗={refused}：{pids:?}");
        assert!(closed, "失敗={refused}：{pids:?}");
        assert_eq!(result(&last, "a1").contains("SUB"), !refused, "{last:#}");
        assert!(result(&last, "a2").contains("SUB"), "{last:#}");
    }
}

/// 使用者按 Esc 中斷子代理：伺服器結束，會話仍在。
#[test]
fn interrupting_the_agent_stops_the_server() {
    let c = Case::new();
    c.project_agent(&c.field());
    let (stub, port) = Stub::start(vec![delegate("a1"), Reply::Stall(vec![message_start()])]);
    let mut tui = Tui::start(&c.sb, port, BAR, &[]);
    tui.send("go\r");
    assert!(is_sub(&stub.request(2)));
    let pids = c.q.pids();
    assert!(pids.len() == 1 && alive(pids[0]), "代理執行中，伺服器應在執行：{pids:?}");
    tui.send(ESC);
    tui.wait("伺服器結束", || !alive(pids[0]));
    assert!(tui.child.try_wait().unwrap().is_none(), "會話不可結束");
}

/// P4：與主會話的伺服器同名時使用主會話的。
#[test]
fn main_session_server_wins_on_the_same_name() {
    for name in ["q", "other"] {
        let c = Case::new();
        c.project_agent(&c.field());
        let main = Server::new(&c.sb, "main");
        let config = c.sb.path("mcp.json");
        std::fs::write(&config, json!({"mcpServers": {name: main.entry()}}).to_string()).unwrap();
        let out = c.run(&args(&["--mcp-config", config.to_str().unwrap(), "--allowed-tools", PING]), once_with_ping());
        let same = name == "q";
        assert!(out.ok && main.pids().len() == 1, "{name}：{}", out.stderr);
        assert_eq!(c.q.pids().len(), usize::from(!same), "{name}：{}", out.stderr);
        assert_eq!((main.calls(), c.q.calls()), if same { (1, 0) } else { (0, 1) }, "{name}：{}", out.stderr);
        assert_eq!(out.stderr.matches("與主會話的伺服器同名").count(), usize::from(same), "{name}：{}", out.stderr);
    }
}

/// H5、H6：專案與 `--add-dir` 的代理檔要資料夾本身受信任；使用者層與 `--agents` 不用。
#[test]
fn project_servers_need_an_exactly_trusted_folder() {
    let rows = [
        (Place::Project, "", false),
        (Place::Project, ".", false),
        (Place::Project, "proj", true),
        (Place::AddDir, "proj", false),
        (Place::AddDir, "extra", true),
        (Place::User, "", true),
        (Place::Flag, "", true),
    ];
    for (place, trusted, starts) in rows {
        let c = Case::new();
        let flags = c.place(place);
        match trusted {
            "" => {}
            "." => c.trust(c.sb.path("proj").parent().unwrap()),
            dir => c.trust(&c.sb.path(dir)),
        }
        let out = c.run_with(&flags, once(), |cmd| {
            cmd.env_remove("OMMD_TRUST_WORKSPACE");
        });
        let case = format!("{place:?}、信任 {trusted:?}：{}", out.stderr);
        assert!(out.ok && out.subs().len() == 1, "{case}");
        assert_eq!(c.q.pids().len(), usize::from(starts), "{case}");
        assert_eq!(out.stderr.matches("的內嵌 MCP 伺服器 q 已略過").count(), usize::from(!starts), "{case}");
    }
}

/// 會話的限制：擋下時警告並寫出原因，代理照常完成。
#[test]
fn session_policy_blocks_inline_servers() {
    let rows: [(Place, &[&str], &str, Option<&str>); 7] = [
        (Place::User, &[], "", None),
        (Place::User, &["--strict-mcp-config"], "", Some("--strict-mcp-config")),
        (Place::Flag, &["--strict-mcp-config"], "", None),
        (Place::Flag, &[], "q", Some("MCP 政策")),
        (Place::Flag, &[], "other", None),
        (Place::Flag, &["--bare"], "", Some("--bare")),
        (Place::Flag, &[], "", None),
    ];
    for (place, extra, denied, blocked) in rows {
        let c = Case::new();
        if !denied.is_empty() {
            c.sb.settings(json!({"deniedMcpServers": [{"serverName": denied}]}));
        }
        let out = c.run(&[c.place(place), args(extra)].concat(), once());
        let case = format!("{place:?} {extra:?} 拒絕 {denied:?}：{}", out.stderr);
        // `--bare` 不提供 `Agent` 工具（FR-021-07），代理不會執行；這一列只核對警告。
        let runs = usize::from(!extra.contains(&"--bare"));
        assert!(out.ok && out.subs().len() == runs, "{case}");
        assert_eq!(c.q.pids().len(), usize::from(blocked.is_none()), "{case}");
        let warning = format!("的內嵌 MCP 伺服器 q 不會啟動：{}", blocked.unwrap_or_default());
        assert_eq!(out.stderr.contains(&warning), blocked.is_some(), "{case}");
    }
}

/// P7：寫錯的項目只警告，代理照常完成。最後一列是正確寫法，沒有任何警告。
#[test]
fn broken_entries_only_warn() {
    const WARNINGS: [&str; 3] = ["MCP 伺服器 nosuch：主會話沒有設定", "MCP server 'q'", "mcpServers 必須是陣列"];
    let c = Case::new();
    let missing = json!({"command": "/nonexistent/sa393", "env": {"K": SECRET}});
    let rows = [
        ("mcpServers:\n  - nosuch\n".to_string(), Some(0)),
        (format!("mcpServers:\n  - q: {missing}\n"), Some(1)),
        (format!("mcpServers:\n  q: {}\n", c.q.entry()), Some(2)),
        (c.field(), None),
    ];
    for (field, warning) in rows {
        c.project_agent(&field);
        let out = c.run(&[], once());
        assert!(out.ok && out.subs().len() == 1, "{field}：{}", out.stderr);
        for (i, text) in WARNINGS.iter().enumerate() {
            assert_eq!(out.stderr.contains(text), warning == Some(i), "{field}：{text}：{}", out.stderr);
        }
        assert_eq!(c.q.pids().len(), usize::from(warning.is_none()), "{field}：{}", out.stderr);
    }
}

/// 伺服器繼承一般環境變數，但收不到 ommd 的金鑰。
#[test]
fn keys_are_not_passed_to_the_server() {
    let c = Case::new();
    c.project_agent(&c.field());
    let out = c.run_with(&[], once(), |cmd| {
        cmd.env("OMMD_API_KEY", "fake-key-1234567890").env("SA393_PLAIN", "visible");
    });
    let env = c.q.read("env");
    assert!(out.ok && env.contains("SA393_PLAIN=visible"), "{}", out.stderr);
    assert!(!env.contains("fake-key-1234567890") && !env.contains("test-fake-token"), "金鑰傳給了伺服器");
}
