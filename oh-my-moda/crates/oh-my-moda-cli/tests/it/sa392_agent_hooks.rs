//! SA-392（REQ-332）：代理定義的 `hooks`，不含 Stop（SA-394）。
//!
//! hook 把收到的輸入附加到檔案，以輸入的份數與內容判斷有沒有執行。
//! 每個「沒有執行」都有只差一個條件、會執行的對照。

use crate::sa381_agent_files::{
    agent_file, any_request_contains, dirs, init_agents, is_sub, message, start_stub, text, write_file, Run, BIN, SENTINEL,
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::TempDir;

/// 子代理要讀的檔案內容；出現在請求中表示 Read 執行了。
const CONTENT: &str = "INPUT-392";
const REASON: &str = "BLOCKED-392";

/// 一份代理定義的 `hooks` 事件：（事件, 命令）。
type Events<'a> = &'a [(&'a str, &'a str)];

pub(crate) struct Case {
    pub(crate) home: TempDir,
    _root: TempDir,
    /// `<root>/parent/proj`。
    work: PathBuf,
    pub(crate) settings: Value,
    managed: Value,
}

impl Case {
    pub(crate) fn new() -> Self {
        let (home, root) = dirs();
        let work = root.path().join("parent/proj");
        write_file(&work.join("input.txt"), CONTENT);
        Self { home, _root: root, work, settings: json!({}), managed: json!({}) }
    }

    /// 記下輸入的命令；`then` 接在後面。
    pub(crate) fn record(&self, name: &str, then: &str) -> String {
        let file = self.home.path().join(name);
        format!("cat >> {}{then}", file.display())
    }

    /// 該 hook 收到的每一份輸入。
    pub(crate) fn inputs(&self, name: &str) -> Vec<Value> {
        let text = std::fs::read_to_string(self.home.path().join(name)).unwrap_or_default();
        serde_json::Deserializer::from_str(&text).into_iter::<Value>().map(|v| v.expect("hook 輸入")).collect()
    }

    /// 使用者層的代理檔，不受資料夾信任限制。
    pub(crate) fn user_agent(&self, name: &str, extra: &str) {
        write_file(&self.home.path().join(format!(".claude/agents/{name}.md")), &agent_file(name, "test agent", extra));
    }

    pub(crate) fn trust(&self, dir: &Path) {
        write_file(&self.home.path().join(".config/ommd/trusted-folders"), &format!("{}\n", dir.display()));
    }

    pub(crate) fn command(&self, args: &[&str], port: u16) -> Command {
        let (settings, managed) = (self.home.path().join("settings.json"), self.home.path().join("managed.json"));
        std::fs::write(&settings, self.settings.to_string()).unwrap();
        std::fs::write(&managed, self.managed.to_string()).unwrap();
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .env("HOME", self.home.path())
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("OMMD_SETTINGS_FILE", settings)
            .env("OMMD_MANAGED_SETTINGS_FILE", managed)
            .env_remove("OMMD_API_KEY")
            .current_dir(&self.work)
            .stdin(Stdio::null());
        cmd
    }

    #[track_caller]
    pub(crate) fn run(&self, args: &[&str], script: Vec<Value>) -> Run {
        let (port, requests) = start_stub(script);
        let args = [&["-p", "go", "--output-format", "stream-json"], args].concat();
        let out = self.command(&args, port).output().unwrap();
        let run = Run {
            requests: requests.lock().unwrap().clone(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            success: out.status.success(),
        };
        assert!(run.success, "stderr={}", run.stderr);
        run
    }
}

/// `hooks` 欄位；PreToolUse、PostToolUse 只比對 Read。
pub(crate) fn hooks_field(events: Events) -> String {
    let mut out = "hooks:\n".to_string();
    for (event, command) in events {
        out.push_str(&format!("  {event}:\n    - matcher: Read\n      hooks:\n        - type: command\n          command: '{command}'\n"));
    }
    out
}

fn hooks_json(event: &str, command: &str) -> Value {
    json!({event: [{"matcher": "Read", "hooks": [{"type": "command", "command": command}]}]})
}

fn call(id: &str, name: &str, input: Value) -> Value {
    message(json!([{"type": "tool_use", "id": id, "name": name, "input": input}]), "tool_use")
}

pub(crate) fn read(id: &str) -> Value {
    call(id, "read", json!({"path": "input.txt"}))
}

pub(crate) fn delegate(id: &str, agent: &str) -> Value {
    call(id, "Agent", json!({"description": "d", "prompt": "go", "subagent_type": agent}))
}

/// 委派給 zt，zt 呼叫一次 Read。
pub(crate) fn one_read() -> Vec<Value> {
    vec![delegate("a1", "zt"), read("r1"), text("sub-end"), text("end")]
}

/// 子代理 `agent` 的請求中有沒有 `needle`。
pub(crate) fn sub_saw(run: &Run, agent: &str, needle: &str) -> bool {
    let body = format!("{SENTINEL} 你是 {agent}。");
    run.requests.iter().map(Value::to_string).any(|r| r.contains(&body) && r.contains(needle))
}

#[test]
fn sa392_only_the_agents_own_calls_trigger_its_hook() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("PreToolUse", &case.record("pre", ""))]));
    let run = case.run(&[], vec![read("m1"), delegate("a1", "zt"), read("r1"), text("sub-end"), text("end")]);
    assert!(!is_sub(&run.requests[1]) && run.requests[1].to_string().contains(CONTENT), "主會話也要呼叫過 Read");
    assert!(sub_saw(&run, "zt", CONTENT), "stderr={}", run.stderr);
    let inputs = case.inputs("pre");
    assert_eq!(inputs.len(), 1, "{inputs:?}；stderr={}", run.stderr);
    assert_eq!((&inputs[0]["tool_name"], &inputs[0]["agent_type"]), (&json!("Read"), &json!("zt")), "{inputs:?}");
    assert!(inputs[0]["agent_id"].as_str().is_some_and(|id| !id.is_empty()), "{inputs:?}");
}

#[test]
fn sa392_exit_2_blocks_the_call_and_tells_the_subagent() {
    for (code, blocked) in [(2, true), (0, false)] {
        let case = Case::new();
        let command = case.record("pre", &format!("; echo {REASON} >&2; exit {code}"));
        case.user_agent("zt", &hooks_field(&[("PreToolUse", &command)]));
        let run = case.run(&[], one_read());
        assert_eq!(case.inputs("pre").len(), 1, "exit {code}；stderr={}", run.stderr);
        assert_eq!(sub_saw(&run, "zt", REASON), blocked, "exit {code}");
        assert_eq!(sub_saw(&run, "zt", CONTENT), !blocked, "exit {code}");
    }
}

#[test]
fn sa392_agent_hook_blocks_even_when_a_settings_hook_allows() {
    let mut case = Case::new();
    let allow = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow"}});
    case.settings = json!({"hooks": hooks_json("PreToolUse", &case.record("settings", &format!("; echo '{allow}'")))});
    case.user_agent("zt", &hooks_field(&[("PreToolUse", &case.record("agent", &format!("; echo {REASON} >&2; exit 2")))]));
    let run = case.run(&[], one_read());
    assert_eq!((case.inputs("settings").len(), case.inputs("agent").len()), (1, 1), "stderr={}", run.stderr);
    assert!(sub_saw(&run, "zt", REASON) && !sub_saw(&run, "zt", CONTENT), "stderr={}", run.stderr);
}

#[test]
fn sa392_another_agent_does_not_trigger_the_hook() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("PreToolUse", &case.record("pre", ""))]));
    case.user_agent("other", "");
    let script = vec![
        delegate("a1", "zt"), read("r1"), text("sub-end"),
        delegate("a2", "other"), read("r2"), text("sub-end"),
        text("end"),
    ];
    let run = case.run(&[], script);
    assert!(sub_saw(&run, "zt", CONTENT) && sub_saw(&run, "other", CONTENT), "stderr={}", run.stderr);
    let kinds: Vec<Value> = case.inputs("pre").iter().map(|i| i["agent_type"].clone()).collect();
    assert_eq!(kinds, ["zt"], "stderr={}", run.stderr);
}

/// 巢狀的子代理只能用內建代理，內文沒有 `SENTINEL`。
#[test]
fn sa392_a_nested_subagent_does_not_trigger_the_outer_hook() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("PreToolUse", &case.record("pre", ""))]));
    let script = vec![
        delegate("a1", "zt"), read("r1"), delegate("a2", "general-purpose"), read("r2"),
        text("nested-end"), text("sub-end"), text("end"),
    ];
    let run = case.run(&[], script);
    assert!(sub_saw(&run, "zt", CONTENT), "stderr={}", run.stderr);
    let nested_read = run.requests.iter().any(|r| !is_sub(r) && r.to_string().contains(CONTENT));
    assert!(nested_read, "巢狀的子代理也要呼叫過 Read；stderr={}", run.stderr);
    let kinds: Vec<Value> = case.inputs("pre").iter().map(|i| i["agent_type"].clone()).collect();
    assert_eq!(kinds, ["zt"], "stderr={}", run.stderr);
}

#[test]
fn sa392_post_tool_use_runs() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("PostToolUse", &case.record("post", ""))]));
    let run = case.run(&[], one_read());
    let inputs = case.inputs("post");
    assert_eq!(inputs.len(), 1, "stderr={}", run.stderr);
    assert_eq!(inputs[0]["agent_type"], "zt", "{inputs:?}");
    assert!(inputs[0]["tool_response"].to_string().contains(CONTENT), "{inputs:?}");
}

#[test]
fn sa392_hooks_run_when_the_agent_is_the_main_session() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("PreToolUse", &case.record("pre", ""))]));
    let run = case.run(&["--agent", "zt"], vec![read("r1"), text("end")]);
    let inputs = case.inputs("pre");
    assert_eq!(inputs.len(), 1, "stderr={}", run.stderr);
    assert!(inputs[0].get("agent_id").is_none(), "{inputs:?}");
}

#[test]
fn sa392_project_agent_hooks_need_the_folder_itself_trusted() {
    for (level, runs) in [("untrusted", 0), ("parent", 0), ("exact", 1)] {
        let case = Case::new();
        match level {
            "parent" => case.trust(case.work.parent().unwrap()),
            "exact" => case.trust(&case.work),
            _ => {}
        }
        let extra = hooks_field(&[("PreToolUse", &case.record("pre", ""))]);
        write_file(&case.work.join(".claude/agents/zt.md"), &agent_file("zt", "test agent", &extra));
        let run = case.run(&[], one_read());
        assert!(sub_saw(&run, "zt", CONTENT), "{level}：代理仍要完成工作；stderr={}", run.stderr);
        assert_eq!(case.inputs("pre").len(), runs, "{level}；stderr={}", run.stderr);
        assert_eq!(run.stderr.matches("PreToolUse 已略過").count(), 1 - runs, "{level}；stderr={}", run.stderr);
    }
}

/// 使用者層的代理檔由 `sa392_only_the_agents_own_calls_trigger_its_hook` 涵蓋，同樣沒有信任資料夾。
#[test]
fn sa392_agents_flag_hooks_run_without_folder_trust() {
    let case = Case::new();
    let agents = json!({"zt": {"description": "d", "prompt": format!("{SENTINEL} 你是 zt。"),
        "hooks": hooks_json("PreToolUse", &case.record("pre", ""))}});
    let run = case.run(&["--agents", &agents.to_string()], one_read());
    assert_eq!(case.inputs("pre").len(), 1, "stderr={}", run.stderr);
    assert!(!run.stderr.contains("已略過"), "stderr={}", run.stderr);
}

#[test]
fn sa392_policies_turn_agent_hooks_off() {
    let cases = [
        ("對照", json!({}), json!({}), 1),
        ("disableAllHooks", json!({"disableAllHooks": true}), json!({}), 0),
        ("allowManagedHooksOnly", json!({}), json!({"allowManagedHooksOnly": true}), 0),
    ];
    for (name, settings, managed, runs) in cases {
        let mut case = Case::new();
        (case.settings, case.managed) = (settings, managed);
        case.user_agent("zt", &hooks_field(&[("PreToolUse", &case.record("pre", ""))]));
        let run = case.run(&[], one_read());
        assert!(sub_saw(&run, "zt", CONTENT), "{name}；stderr={}", run.stderr);
        assert_eq!(case.inputs("pre").len(), runs, "{name}；stderr={}", run.stderr);
    }
}

#[test]
fn sa392_a_malformed_hooks_field_skips_the_whole_agent() {
    let case = Case::new();
    case.user_agent("zt", "hooks: hello\n");
    case.user_agent("other", "");
    let run = case.run(&[], vec![delegate("a1", "zt"), text("end")]);
    let agents = init_agents(&run.stdout);
    assert!(agents.contains(&"other".to_string()) && !agents.contains(&"zt".to_string()), "{agents:?}");
    assert!(any_request_contains(&run, "Invalid subagent_type: zt"), "stderr={}", run.stderr);

    let (port, _) = start_stub(vec![]);
    let out = case.command(&["doctor"], port).output().unwrap();
    let report = String::from_utf8_lossy(&out.stdout);
    let line = report.lines().find(|l| l.contains("zt.md")).unwrap_or_else(|| panic!("doctor 沒有列出 zt.md：{report}"));
    assert!(line.contains("hooks"), "{line}");
}

#[test]
fn sa392_stop_hooks_only_warn() {
    let case = Case::new();
    case.user_agent("zt", &hooks_field(&[("PreToolUse", &case.record("pre", "")), ("Stop", &case.record("stop", ""))]));
    let run = case.run(&[], one_read());
    assert_eq!((case.inputs("pre").len(), case.inputs("stop").len()), (1, 0), "stderr={}", run.stderr);
    assert_eq!(run.stderr.matches("hooks.Stop 目前不會執行").count(), 1, "stderr={}", run.stderr);
}
