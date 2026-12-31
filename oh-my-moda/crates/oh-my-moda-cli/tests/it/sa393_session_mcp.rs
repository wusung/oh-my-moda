//! SA-393 第 2 張：代理是主會話時（`--agent`、設定 `agent`、接回會話），其 `mcpServers`
//! 內嵌伺服器在會話期間啟動、會話結束時關閉（REQ-332 P8）。
//!
//! 每個「沒有啟動」都有只差一個條件、會啟動的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{Reply, Stub, text};
use crate::d217_support::{Sandbox, Tui, BAR, ESC};
use crate::sa381_agent_files::{agent_file, is_sub, tool_names, write_file, SENTINEL};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use uuid::Uuid;

const STUB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sa305_mcp_server.py");
const PING: &str = "mcp__q__ping";
/// 伺服器設定中的假金鑰，任何警告都不可印出。
const SECRET: &str = "S393-SECRET-VALUE";
const ZT: &str = "zt";
const HELPER_MARK: &str = "HELPER-ZT-SENTINEL";

struct Server(PathBuf);

impl Server {
    fn new(sb: &Sandbox, dir: &str) -> Self {
        let dir = sb.path(dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn entry(&self) -> Value {
        let script = r#"echo $$ >> "$Q_DIR/pids"; env > "$Q_DIR/env"; exec python3 -I "$Q_STUB""#;
        json!({"command": "sh", "args": ["-c", script], "env": {
            "Q_DIR": self.0, "Q_STUB": STUB, "Q_SECRET": SECRET,
            "STUB_PAGES": "[[\"ping\"]]", "STUB_LOG": self.0.join("log"),
        }})
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.join(file)).unwrap_or_default()
    }

    /// 每次啟動的行程編號。
    fn pids(&self) -> Vec<u32> {
        self.read("pids").lines().map(|l| l.trim().parse().unwrap()).collect()
    }

    fn calls(&self) -> usize {
        self.read("log").matches("\"tools/call\"").count()
    }
}

/// 行程是否還在執行；已結束但還沒被回收的不算。
fn alive(pid: u32) -> bool {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    stat.rsplit(')').next().is_some_and(|rest| !rest.trim().is_empty() && !rest.trim_start().starts_with('Z'))
}

/// 代理定義放在哪裡。
#[derive(Clone, Copy, Debug)]
enum Place {
    Project,
    User,
    AddDir,
    Flag,
}

struct Case {
    sb: Sandbox,
    q: Server,
}

impl Case {
    fn new() -> Self {
        let sb = Sandbox::new();
        let q = Server::new(&sb, "q");
        Self { sb, q }
    }

    /// 代理檔的 `mcpServers`：內嵌一個伺服器 `q`（清單形式）。
    fn field(&self) -> String {
        format!("mcpServers:\n  - q: {}\n", self.q.entry())
    }

    fn project_agent(&self, extra: &str) {
        write_file(&self.sb.path("proj/.claude/agents/zt.md"), &agent_file("zt", "Zt test agent", extra));
    }

    /// 把內嵌 `q` 的代理放在 `place`，回傳需要的參數。
    fn place(&self, place: Place) -> Vec<String> {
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

    /// `--mcp-config`：主會話另設伺服器 `other`，回傳設定檔路徑。
    fn other_config(&mut self) -> String {
        let other = Server::new(&self.sb, "other");
        let path = self.sb.path("mcp.json");
        std::fs::write(&path, json!({"mcpServers": {"other": other.entry()}}).to_string()).unwrap();
        path.to_str().unwrap().to_string()
    }

    fn trust(&self, dir: &Path) {
        write_file(&self.sb.path("home/.config/ommd/trusted-folders"), &format!("{}\n", dir.display()));
    }

    fn command(&self, port: u16, args: &[String]) -> Command {
        let mut cmd = self.sb.command(port, &["-p", "go"]);
        cmd.args(args).stdin(Stdio::null());
        cmd
    }

    /// `ommd -p`；`setup` 可調整環境變數。
    fn run_with(&self, args: &[String], replies: Vec<Reply>, setup: impl FnOnce(&mut Command)) -> Out {
        let (stub, port) = Stub::start(replies);
        let mut cmd = self.command(port, args);
        setup(&mut cmd);
        let out = cmd.output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!stderr.contains(SECRET), "警告不可印出設定內容：{stderr}");
        let requests = (1..=stub.received()).map(|n| stub.request(n)).collect();
        Out { ok: out.status.success(), stderr, requests }
    }

    fn run(&self, args: &[String], replies: Vec<Reply>) -> Out {
        self.run_with(args, replies, |_| {})
    }
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn tool(id: &str, name: &str, input: Value) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": id, "name": name, "input": input})])
}

fn say(t: &str) -> Reply {
    Reply::Json(vec![text(t)])
}

fn delegate(id: &str) -> Reply {
    tool(id, "Agent", json!({"description": id, "prompt": format!("task {id}"), "subagent_type": "zt"}))
}

/// 委派一次，子代理直接回答。
fn once() -> Vec<Reply> {
    vec![delegate("a1"), say("SUB"), say("end")]
}

/// P1：`--agent` 讓代理成為主會話；每個請求都有內嵌伺服器的工具，結束後行程關閉。
#[test]
fn the_session_agent_starts_its_servers() {
    for with_agent in [true, false] {
        let c = Case::new();
        c.project_agent(&c.field());
        let args = if with_agent { args(&["--agent", ZT]) } else { Vec::new() };
        let out = c.run(&args, vec![say("end")]);
        assert!(out.ok, "with_agent={with_agent}：{}", out.stderr);
        assert!(!out.requests.is_empty(), "with_agent={with_agent}：{}", out.stderr);
        for request in &out.requests {
            assert_eq!(
                tool_names(request).contains(&PING.to_string()),
                with_agent,
                "with_agent={with_agent}：{request:#}"
            );
        }
        let pids = c.q.pids();
        assert_eq!(pids.len(), usize::from(with_agent), "with_agent={with_agent}：{pids:?}");
        if let Some(pid) = pids.last() {
            assert!(!alive(*pid), "with_agent={with_agent}：伺服器行程 {pid} 尚未結束");
        }
    }
}

/// 呼叫工具仍須核准。
#[test]
fn calls_still_need_approval() {
    for allowed in [false, true] {
        let c = Case::new();
        c.project_agent(&c.field());
        let flags = if allowed { args(&["--allowed-tools", PING]) } else { Vec::new() };
        let out = c.run(&flags, vec![tool("t1", PING, json!({"text": "x"})), say("end")]);
        assert!(out.ok, "allowed={allowed}：{}", out.stderr);
        assert_eq!(c.q.calls(), usize::from(allowed), "allowed={allowed}：{}", out.stderr);
    }
}

/// `tools` 不限制內嵌伺服器工具，`disallowedTools` 能擋；`--mcp-config` 的伺服器仍受 `tools` 限制。
#[test]
fn tools_field_does_not_limit_but_disallowed_does() {
    let rows: [(&str, Vec<String>, &[&str], &[&str]); 5] = [
        ("tools: Read\n", vec![], &[PING, "read"], &[]),
        ("tools: Read\ndisallowedTools: mcp__other\n", vec![], &[PING, "read"], &[]),
        ("tools: Read\ndisallowedTools: mcp__q\n", vec![], &["read"], &[]),
        ("tools: Read\ndisallowedTools: mcp__q__ping\n", vec![], &["read"], &[]),
        ("tools: Read\n", vec![], &[PING, "read"], &["mcp__other__ping"]),
    ];
    for (extra, mut flags, present, absent) in rows {
        let mut c = Case::new();
        if extra == "tools: Read\n" && flags.is_empty() {
            // 第 5 列：另外加 --mcp-config 伺服器 `other`
            flags.push(c.other_config());
        }
        c.project_agent(&format!("{extra}{}", c.field()));
        let out = c.run(&flags, vec![say("end")]);
        let case = format!("{extra:?}：{}", out.stderr);
        assert!(out.ok, "{case}");
        assert!(!out.requests.is_empty(), "{case}");
        let names = tool_names(&out.requests[0]);
        for p in present {
            assert!(names.contains(&p.to_string()), "{case}：缺少 {p}，實際 {names:?}");
        }
        for a in absent {
            assert!(!names.contains(&a.to_string()), "{case}：不該有 {a}，實際 {names:?}");
        }
        assert_eq!(c.q.pids().len(), 1, "{case}");
    }
}

/// 與主會話的伺服器同名：內嵌的不啟動、警告一次、呼叫到主會話的伺服器。
#[test]
fn main_session_server_wins_on_the_same_name() {
    for name in ["q", "other"] {
        let c = Case::new();
        c.project_agent(&c.field());
        let main = Server::new(&c.sb, "main");
        let config = c.sb.path("mcp.json");
        std::fs::write(&config, json!({"mcpServers": {name: main.entry()}}).to_string()).unwrap();
        let out = c.run(&args(&["--mcp-config", config.to_str().unwrap()]), vec![say("end")]);
        let same = name == "q";
        assert!(out.ok, "{name}：{}", out.stderr);
        assert_eq!(c.q.pids().len(), usize::from(!same), "{name}：{}", out.stderr);
        assert_eq!(main.pids().len(), 1, "{name}：{}", out.stderr);
        assert_eq!(
            out.stderr.matches("與主會話的伺服器同名").count(),
            usize::from(same),
            "{name}：{}",
            out.stderr
        );
    }
}

/// 設定 `agent` 也會啟動；代理名不存在時靜默忽略。
#[test]
fn the_agent_setting_starts_servers_too() {
    let c = Case::new();
    c.project_agent(&c.field());
    c.sb.settings(json!({"agent": ZT}));
    let out = c.run(&[], vec![say("end")]);
    assert!(out.ok, "{}", out.stderr);
    assert_eq!(c.q.pids().len(), 1, "{}", out.stderr);

    let c = Case::new();
    c.project_agent(&c.field());
    c.sb.settings(json!({"agent": "no-such-agent-zt"}));
    let out = c.run(&[], vec![say("end")]);
    assert!(out.ok, "{}", out.stderr);
    assert_eq!(c.q.pids().len(), 0, "{}", out.stderr);
}

/// 政策與資料夾信任仍舊套用；未啟動的都有警告，會話成功。
#[test]
fn policy_and_trust_still_apply() {
    let rows: [(Place, &[&str], &str, bool)] = [
        (Place::User, &["--strict-mcp-config"], "", false),
        (Place::Flag, &["--strict-mcp-config"], "", true),
        (Place::Flag, &[], "q", false),
        (Place::Flag, &["--bare"], "", false),
        (Place::Project, "", false),
        (Place::Project, "proj", true),
    ];
    for (place, extra, denied, starts) in rows {
        let mut c = Case::new();
        if !denied.is_empty() {
            c.sb.settings(json!({"deniedMcpServers": [{"serverName": denied}]}));
        }
        let flags = c.place(place);
        let out = c.run_with(&[flags, args(extra)].concat(), once(), |cmd| {
            if matches!(place, Place::Project) {
                cmd.env_remove("OMMD_TRUST_WORKSPACE");
            }
        });
        let case = format!("{place:?} {extra:?} 拒絕 {denied:?}：{}", out.stderr);
        assert!(out.ok, "{case}");
        let runs = usize::from(!extra.contains(&"--bare"));
        assert_eq!(out.subs().len(), runs, "{case}");
        assert_eq!(c.q.pids().len(), usize::from(starts), "{case}");
        let blocked = !starts;
        assert_eq!(
            out.stderr.contains("不會啟動") || out.stderr.contains("已略過"),
            blocked,
            "{case}：未啟動應有警告，啟動不應有"
        );
    }
}

/// 引用不存在的名稱只警告一次，會話成功。
#[test]
fn an_unknown_reference_only_warns() {
    let c = Case::new();
    c.project_agent("mcpServers:\n  - nosuch\n");
    let out = c.run(&args(&["--agent", ZT]), vec![say("end")]);
    assert!(out.ok, "{}", out.stderr);
    assert_eq!(
        out.stderr.matches("MCP 伺服器 nosuch：主會話沒有設定").count(),
        1,
        "{}",
        out.stderr
    );
    assert_eq!(c.q.pids().len(), 0, "{}", out.stderr);
}

/// 主會話委派的子代理受該子代理自己的 `tools` 限制。
#[test]
fn delegated_agents_follow_their_own_tools() {
    for (helper_tools, expect_ping) in [("tools: Read\n", false), ("", true)] {
        let c = Case::new();
        c.project_agent(&c.field());
        let helper = format!(
            "---\nname: helper\ndescription: h\n{helper_tools}---\n\n{HELPER_MARK} 你是 helper。\n"
        );
        write_file(&c.sb.path("proj/.claude/agents/helper.md"), &helper);
        let out = c.run(&args(&["--agent", ZT]), vec![delegate("h1"), say("end")]);
        assert!(out.ok, "helper_tools={helper_tools:?}：{}", out.stderr);
        let helper_reqs: Vec<&Value> = out
            .requests
            .iter()
            .filter(|r| r.to_string().contains(HELPER_MARK))
            .collect();
        assert_eq!(helper_reqs.len(), 1, "helper_tools={helper_tools:?}：{}", out.stderr);
        assert_eq!(
            tool_names(helper_reqs[0]).contains(&PING.to_string()),
            expect_ping,
            "helper_tools={helper_tools:?}：{helper_reqs:#?}"
        );
        assert_eq!(c.q.pids().len(), 1, "helper_tools={helper_tools:?}：{:?}", c.q.pids());
    }
}

/// 接回會話會再啟動一次。
#[test]
fn a_resumed_session_starts_them_again() {
    let c = Case::new();
    c.project_agent(&c.field());
    let id = Uuid::new_v4();
    let out = c.run(&args(&["--session-id", &id.to_string(), "--agent", ZT]), vec![say("end")]);
    assert!(out.ok, "{}", out.stderr);
    assert_eq!(c.q.pids().len(), 1, "{}", out.stderr);
    let first = c.q.pids().last().copied();
    assert!(first.is_some_and(|p| !alive(p)));

    let out = c.run(&args(&["--resume", &id.to_string()]), vec![say("end")]);
    assert!(out.ok, "{}", out.stderr);
    assert_eq!(c.q.pids().len(), 2, "{}", out.stderr);
    let second = c.q.pids().last().copied();
    assert!(second.is_some_and(|p| !alive(p) && p != first.unwrap()));

    // 對照：第一次不給 --agent，兩次都是 0 個
    let c = Case::new();
    c.project_agent(&c.field());
    let id = Uuid::new_v4();
    let out = c.run(&args(&["--session-id", &id.to_string()]), vec![say("end")]);
    assert!(out.ok, "{}", out.stderr);
    assert_eq!(c.q.pids().len(), 0, "{}", out.stderr);
    let out = c.run(&args(&["--resume", &id.to_string()]), vec![say("end")]);
    assert!(out.ok, "{}", out.stderr);
    assert_eq!(c.q.pids().len(), 0, "{}", out.stderr);
}

/// 互動模式會話也提供內嵌伺服器工具，結束後行程關閉。
#[test]
fn the_interactive_session_offers_them() {
    let c = Case::new();
    c.project_agent(&format!("tools: Read\n{}", c.field()));
    let (stub, port) = Stub::start(vec![tool("t1", PING, json!({"text": "x"})), say("end")]);
    let mut tui = Tui::start(&c.sb, port, BAR, &["--agent", ZT]);
    tui.wait("伺服器已連線", || c.q.read("log").contains("tools/list"));
    tui.send("go\r");
    tui.wait("第二個請求", || stub.received() >= 2);
    let names = tool_names(&stub.request(2));
    assert!(names.contains(&PING.to_string()), "缺少 PING：{names:?}");
    assert!(names.iter().any(|n| n == "read"), "缺少 read：{names:?}");
    assert!(!names.iter().any(|n| n == "bash"), "不該有 bash：{names:?}");
    let _ = ESC;
    let _ = BAR;
    tui.send("/exit\r");
    tui.wait_exit();
}
