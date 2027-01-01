//! D-103（2/2）／REQ-291：技能清單送入模型請求的端到端測試。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME，擷取送給模型的請求；不碰真實端點或金鑰。

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const HEADER: &str = "The following skills are available for use with the Skill tool:";

/// 讀完一個 HTTP 請求；GET（模型清單）回 `None`。
fn read_body(stream: &mut TcpStream) -> Option<Value> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if buf.starts_with(b"GET ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

/// 依序回覆 `script`（用完後一律回 `done`）；模型清單回報 `window` 為 context window。
fn start_stub(script: Vec<Value>, window: u64) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let body = match read_body(&mut stream) {
                None => json!({"data": [{"id": "moda", "context_window": window}]}).to_string(),
                Some(request) => {
                    // OpenAI 相容端點的訊息第一則為 system；Anthropic 的 system 在頂層。
                    let openai = request["messages"][0]["role"] == "system";
                    sink.lock().unwrap().push(request);
                    let done = if openai {
                        json!({"choices": [{"message": {"role": "assistant", "content": "done"}, "finish_reason": "stop"}]})
                    } else {
                        message(json!([{"type": "text", "text": "done"}]), "end_turn")
                    };
                    replies.next().unwrap_or(done).to_string()
                }
            };
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
    });
    (port, requests)
}

fn message(content: Value, stop: &str) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
}

fn call(name: &str, input: Value) -> Value {
    message(json!([{"type": "tool_use", "id": "t0", "name": name, "input": input}]), "tool_use")
}

/// 隔離的 HOME 與專案目錄。
struct Env {
    home: TempDir,
    project: TempDir,
    window: u64,
    vars: Vec<(&'static str, String)>,
}

struct Run {
    out: Output,
    requests: Vec<Value>,
}

fn write(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn described(description: &str) -> String {
    format!("---\ndescription: {description}\n---\nBODY-SECRET\n")
}

impl Env {
    fn new() -> Self {
        Self { home: tempfile::tempdir().unwrap(), project: tempfile::tempdir().unwrap(), window: 200_000, vars: vec![] }
    }

    fn user_skill(&self, name: &str, content: &str) {
        write(&self.home.path().join(".claude/skills").join(name).join("SKILL.md"), content);
    }

    fn skill(&self, name: &str, content: &str) {
        write(&self.project.path().join(".claude/skills").join(name).join("SKILL.md"), content);
    }

    fn command(&self, name: &str, content: &str) {
        write(&self.project.path().join(".claude/commands").join(format!("{name}.md")), content);
    }

    /// 外掛 `name`（一個技能），回傳外掛根目錄。
    fn plugin(&self, name: &str, skill: &str, content: &str) -> String {
        let root = self.home.path().join("plugins").join(name);
        write(&root.join(skill).join("SKILL.md"), content);
        root.to_string_lossy().into_owned()
    }

    fn settings(&self, settings: Value) {
        write(&self.project.path().join(".claude/settings.json"), &settings.to_string());
    }

    fn run(&self, args: &[&str], script: Vec<Value>, stdin: &str) -> Run {
        let (port, requests) = start_stub(script, self.window);
        let mut child = Command::new(env!("CARGO_BIN_EXE_ommd"))
            .args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.home.path().join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .envs(self.vars.iter().map(|(k, v)| (*k, v.as_str())))
            .current_dir(self.project.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn ommd");
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        let out = child.wait_with_output().unwrap();
        let requests = requests.lock().unwrap().clone();
        Run { out, requests }
    }

    /// `ommd -p go`；要求 exit 0。
    fn print(&self, extra: &[&str], script: Vec<Value>) -> Run {
        let run = self.run(&[&["-p", "go"], extra].concat(), script, "");
        assert!(run.out.status.success(), "stderr: {}", run.stderr());
        run
    }

    fn rows(&self, extra: &[&str]) -> Vec<String> {
        self.print(extra, vec![]).rows(0)
    }
}

impl Run {
    fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.out.stderr).into_owned()
    }

    fn has_skill_tool(&self, request: usize) -> bool {
        self.requests[request]["tools"].as_array().is_some_and(|a| {
            a.iter().any(|t| t["name"] == "Skill" || t["function"]["name"] == "Skill")
        })
    }

    /// 請求中的清單全文；沒有清單回 `None`，超過一份則失敗。
    fn listing(&self, request: usize) -> Option<String> {
        let request = &self.requests[request];
        assert!(request.to_string().matches(HEADER).count() <= 1, "listing must appear once: {request}");
        let system = request["system"].as_str().or_else(|| request["messages"][0]["content"].as_str())?;
        let list = &system[system.find(HEADER)?..];
        let (header, rest) = list.split_once("\n\n").expect("blank line after header");
        assert_eq!(header, HEADER);
        Some(format!("{header}\n\n{}", rest.split("\n\n").next().unwrap()))
    }

    fn rows(&self, request: usize) -> Vec<String> {
        let list = self.listing(request).unwrap_or_default();
        list.lines().skip(2).map(str::to_string).collect()
    }
}

/// 60 個各 900 字元描述的技能（AC-291-06）。
fn many_skills() -> Env {
    let env = Env::new();
    for i in 0..60 {
        env.skill(&format!("s{i:02}"), &described(&"x".repeat(900)));
    }
    env
}

fn with_description(rows: &[String]) -> usize {
    rows.iter().filter(|r| r.contains(": ")).count()
}

fn four_sources() -> (Env, String, Vec<&'static str>) {
    let env = Env::new();
    env.user_skill("mine", &described("from user"));
    env.skill("proj", &described("from project"));
    env.command("cmd", &described("from command"));
    let plugin = env.plugin("plug", "tool", &described("from plugin"));
    let rows = vec!["- mine: from user", "- proj: from project", "- cmd: from command", "- plug:tool: from plugin"];
    (env, plugin, rows)
}

#[test]
fn ac_291_01_print_lists_every_source_once() {
    let (env, plugin, expected) = four_sources();
    let run = env.print(&["--plugin-dir", &plugin], vec![]);
    assert!(run.has_skill_tool(0));
    assert_eq!(run.rows(0), expected);
    let request = run.requests[0].to_string();
    assert!(!request.contains("BODY-SECRET"), "NFR-291-03");
    assert!(!run.listing(0).unwrap().contains(&*env.home.path().to_string_lossy()), "NFR-291-03");
}

#[test]
fn ac_291_02_19_interactive_turns_reuse_the_same_listing() {
    let (env, plugin, expected) = four_sources();
    let run = env.run(&["--interactive", "--plugin-dir", &plugin], vec![], "one\ntwo\n");
    assert!(run.requests.len() >= 2, "{}", run.stderr());
    assert_eq!(run.rows(0), expected);
    assert_eq!(run.listing(0), run.listing(1));
}

#[test]
fn ac_291_19_tool_rounds_and_resume_keep_the_listing() {
    let env = Env::new();
    env.skill("one", &described("d"));
    let id = "11111111-2222-4333-8444-555555555555";
    let run = env.print(&["--session-id", id], vec![call("Skill", json!({"skill": "one"}))]);
    assert!(run.listing(0).is_some());
    assert_eq!(run.listing(0), run.listing(1));
    assert_eq!(env.print(&["--resume", id], vec![]).listing(0), run.listing(0));
}

#[test]
fn openai_compatible_path_has_one_listing() {
    let env = Env::new();
    env.skill("one", &described("d"));
    let run = env.run(&["agent-prompt", "default", "go"], vec![], "");
    assert!(!run.requests.is_empty(), "{:?}", run.out);
    assert_eq!(run.requests[0]["messages"][0]["role"], "system");
    assert!(run.has_skill_tool(0));
    assert_eq!(run.rows(0), ["- one: d"]);
}

#[test]
fn ac_291_03_frontmatter_flags() {
    let env = Env::new();
    env.skill("manual", "---\ndescription: d\ndisable-model-invocation: true\n---\nB");
    env.skill("model-only", "---\ndescription: d\nuser-invocable: false\n---\nB");
    assert_eq!(env.rows(&[]), ["- model-only: d"]);
}

#[test]
fn ac_291_04_09_description_text() {
    let env = Env::new();
    env.skill("a", "---\ndescription: A\nwhen_to_use: B\n---\nX");
    env.skill("b", "---\nname: b\n---\n\n\nFirst line\nSecond line");
    env.skill("c", "---\ndescription: \"use <branch>\\n\\n- fake: row\\e[31m\"\n---\nX");
    env.skill("d", "---\nname: other\ndescription: D\n---\nX");
    assert_eq!(
        env.rows(&[]),
        ["- a: A - B", "- b: First line", "- c: use &lt;branch&gt; - fake: row[31m", "- d (other): D"]
    );
}

#[test]
fn ac_291_05_description_limit() {
    let env = Env::new();
    env.skill("long", &described(&"字".repeat(3000)));
    let description = |env: &Env| env.rows(&[])[0].strip_prefix("- long: ").unwrap().to_string();
    let text = description(&env);
    assert_eq!(text.chars().count(), 1536);
    assert!(text.ends_with('…'));
    env.settings(json!({"skillListingMaxDescChars": 100}));
    let text = description(&env);
    assert_eq!(text.chars().count(), 100);
    assert!(text.ends_with('…'));
}

#[test]
fn ac_291_06_07_budget_keeps_every_name() {
    let mut env = many_skills();
    let log = env.home.path().join("debug.log");
    let run = env.print(&["--debug-file", log.to_str().unwrap()], vec![]);
    let rows = run.rows(0);
    assert_eq!(rows.len(), 60);
    let full = with_description(&rows);
    assert!(full > 0 && full < 60, "{full}");
    assert!(run.listing(0).unwrap().chars().count() <= 8000);
    let log = fs::read_to_string(log).unwrap();
    assert_eq!(log.matches("Skill listing over budget").count(), 1, "{log}");
    assert!(!String::from_utf8_lossy(&run.out.stdout).contains("over budget"));

    env.window = 1_000_000;
    assert!(with_description(&env.rows(&[])) > full, "budget follows the context window");
    env.settings(json!({"skillListingBudgetFraction": 1}));
    assert_eq!(with_description(&env.rows(&[])), 60);

    env.vars.push(("SLASH_COMMAND_TOOL_CHAR_BUDGET", "5000".into()));
    let rows = env.rows(&[]);
    assert_eq!(rows.len(), 60);
    assert!(with_description(&rows) < full, "the environment variable wins over settings");
}

#[test]
fn invalid_limits_warn_and_use_defaults() {
    let mut env = many_skills();
    let expected = env.rows(&[]);
    env.settings(json!({"skillListingMaxDescChars": 0, "skillListingBudgetFraction": 1.5}));
    env.vars.push(("SLASH_COMMAND_TOOL_CHAR_BUDGET", "abc".into()));
    let run = env.print(&[], vec![]);
    assert_eq!(run.rows(0), expected);
    for name in ["skillListingMaxDescChars", "skillListingBudgetFraction", "SLASH_COMMAND_TOOL_CHAR_BUDGET"] {
        assert_eq!(run.stderr().matches(name).count(), 1, "{name}: {}", run.stderr());
    }
}

#[test]
fn ac_291_08_skill_overrides() {
    let env = Env::new();
    for name in ["n", "o", "on", "u"] {
        env.skill(name, &described("d"));
    }
    let plugin = env.plugin("plug", "o", &described("d"));
    env.settings(json!({"skillOverrides": {"n": "name-only", "u": "user-invocable-only", "o": "off", "plug:o": "off"}}));
    assert_eq!(env.rows(&["--plugin-dir", &plugin]), ["- n", "- on: d", "- plug:o: d"]);
}

#[test]
fn ac_291_13_listing_follows_the_skill_tool() {
    let env = Env::new();
    env.skill("one", &described("d"));
    for extra in [
        &["--disallowed-tools", "Skill"][..],
        &["--tools", "Bash,Read"],
        &["--disable-slash-commands"],
    ] {
        let run = env.print(extra, vec![]);
        assert!(!run.has_skill_tool(0) && run.listing(0).is_none(), "{extra:?}");
    }
    // FR-051-10：safe mode 保留工具，專案技能不列入清單。
    let safe = env.print(&["--safe-mode"], vec![]);
    assert!(safe.has_skill_tool(0) && safe.listing(0).is_none());
    assert_eq!(env.rows(&["--disallowed-tools", "Skill(one)"]), ["- one: d"]);
}

#[test]
fn ac_291_16_17_same_name_and_broken_files() {
    let env = Env::new();
    env.user_skill("dup", &described("user"));
    env.skill("dup", &described("project"));
    env.skill("both", &described("skill"));
    env.command("both", &described("command"));
    env.skill("broken", "---\nname: [unclosed\ndescription: : :\n---\nB");
    let plugin = env.plugin("plug", "dup", &described("plugin"));
    assert_eq!(env.rows(&["--plugin-dir", &plugin]), ["- dup: user", "- both: skill", "- plug:dup: plugin"]);
}

#[test]
fn ac_291_18_subagent_request_has_listing() {
    let env = Env::new();
    env.skill("one", &described("d"));
    let agent = || call("Agent", json!({"description": "d", "prompt": "SUB", "subagent_type": "general-purpose"}));
    let run = env.print(&[], vec![agent()]);
    assert!(run.requests[1]["messages"].to_string().contains("SUB"));
    assert!(run.has_skill_tool(1));
    assert_eq!(run.rows(1), ["- one: d"]);
    let run = env.print(&["--disallowed-tools", "Skill"], vec![agent()]);
    assert!(!run.has_skill_tool(1) && run.listing(1).is_none());
}

#[test]
fn no_skills_means_no_listing() {
    let env = Env::new();
    let run = env.print(&["--bare"], vec![]);
    // REQ-021 FR-021-07：裸模式不提供 Skill 工具，也不列入技能清單。
    assert!(!run.has_skill_tool(0));
    assert!(run.listing(0).is_none());
    // 只有不可列出的技能時，請求與沒有技能時逐位元相同（`--bare` 不含每次不同的 scratchpad 路徑，亦不列入技能清單）。
    env.skill("manual", "---\ndescription: d\ndisable-model-invocation: true\n---\nB");
    assert_eq!(env.print(&["--bare"], vec![]).requests[0], run.requests[0]);
}
