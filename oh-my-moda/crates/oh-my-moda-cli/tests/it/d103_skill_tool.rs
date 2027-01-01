//! D-103（1/2）／REQ-291：`Skill` 工具端到端測試。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME，擷取送給模型的請求；不碰真實端點或金鑰。

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 讀完一個 HTTP 請求；GET（模型清單）回 `None`。
fn read_body(stream: &mut std::net::TcpStream) -> Option<Value> {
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

/// 依序回覆 `script`（用完後一律回 `done`），記錄每個請求本文。
fn start_stub(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (status, body) = match read_body(&mut stream) {
                None => ("404 Not Found", "{}".to_string()),
                Some(request) => {
                    sink.lock().unwrap().push(request);
                    ("200 OK", replies.next().unwrap_or_else(|| text("done")).to_string())
                }
            };
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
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

fn text(t: &str) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn")
}

/// 一則回應內的多個工具呼叫；id 依序為 `<prefix>0`、`<prefix>1`…
fn calls(prefix: &str, calls: &[(&str, Value)]) -> Value {
    let blocks: Vec<Value> = calls
        .iter()
        .enumerate()
        .map(|(i, (name, input))| json!({"type": "tool_use", "id": format!("{prefix}{i}"), "name": name, "input": input}))
        .collect();
    message(json!(blocks), "tool_use")
}

fn skill(id: &str, name: &str, args: &str) -> Value {
    let input = if args.is_empty() { json!({"skill": name}) } else { json!({"skill": name, "args": args}) };
    calls(id, &[("Skill", input)])
}

/// 隔離的 HOME 與專案目錄。
struct Env {
    home: TempDir,
    project: TempDir,
}

struct Run {
    out: Output,
    requests: Vec<Value>,
}

impl Env {
    fn new() -> Self {
        Self { home: tempfile::tempdir().unwrap(), project: tempfile::tempdir().unwrap() }
    }

    fn user_skill(&self, name: &str, content: &str) -> PathBuf {
        write(&self.home.path().join(".claude/skills").join(name).join("SKILL.md"), content)
    }

    fn project_skill(&self, name: &str, content: &str) -> PathBuf {
        write(&self.project.path().join(".claude/skills").join(name).join("SKILL.md"), content)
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

    fn run(&self, args: &[&str], script: Vec<Value>) -> Run {
        let (port, requests) = start_stub(script);
        let out = Command::new(BIN)
            .args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.home.path().join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.project.path())
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        let requests = requests.lock().unwrap().clone();
        Run { out, requests }
    }

    /// `ommd -p go`，模型依 `script` 回覆；要求 exit 0。
    fn print(&self, extra: &[&str], script: Vec<Value>) -> Run {
        let run = self.run(&[&["-p", "go"], extra].concat(), script);
        assert!(run.out.status.success(), "stderr: {}", String::from_utf8_lossy(&run.out.stderr));
        run
    }

    /// 呼叫一次 `Skill`，回傳 (tool_result 文字, is_error, 後續 user 文字)。
    fn call(&self, extra: &[&str], name: &str, args: &str) -> (String, bool, Vec<String>) {
        let run = self.print(extra, vec![skill("t", name, args)]);
        let (content, is_error) = run.result("t0");
        (content, is_error, run.follow_ups(1))
    }
}

fn write(path: &Path, content: &str) -> PathBuf {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
    path.parent().unwrap().canonicalize().unwrap()
}

impl Run {
    fn tools(&self, request: usize) -> Vec<String> {
        self.requests[request]["tools"]
            .as_array()
            .map(|a| a.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    }

    /// 最後一個請求中，指定 tool_use 的結果。
    fn result(&self, id: &str) -> (String, bool) {
        let messages = self.requests.last().unwrap()["messages"].as_array().unwrap();
        let block = messages
            .iter()
            .flat_map(|m| m["content"].as_array().into_iter().flatten())
            .find(|b| b["type"] == "tool_result" && b["tool_use_id"] == id)
            .unwrap_or_else(|| panic!("no tool_result {id}: {messages:?}"));
        (block["content"].as_str().unwrap().to_string(), block["is_error"].as_bool().unwrap_or(false))
    }

    /// 第 `request` 個請求最後一則 user 訊息中，tool_result 之後的文字；同時確認訊息順序合法。
    fn follow_ups(&self, request: usize) -> Vec<String> {
        let messages = self.requests[request]["messages"].as_array().unwrap();
        for (i, m) in messages.iter().enumerate() {
            assert_eq!(m["role"], if i % 2 == 0 { "user" } else { "assistant" }, "roles must alternate: {messages:?}");
        }
        let blocks = messages.last().unwrap()["content"].as_array().unwrap();
        let first_text = blocks.iter().position(|b| b["type"] == "text").unwrap_or(blocks.len());
        assert!(blocks[first_text..].iter().all(|b| b["type"] == "text"), "tool_result after text: {blocks:?}");
        blocks[first_text..].iter().map(|b| b["text"].as_str().unwrap().to_string()).collect()
    }
}

const PLAIN: &str = "---\ndescription: d\n---\nBODY-PLAIN\n";

// ---------- AC-291-10 ----------

#[test]
fn ac_291_10_launches_and_expands_arguments() {
    let env = Env::new();
    let dir = env.project_skill("greet", "---\nname: greet\ndescription: d\n---\nSay $ARGUMENTS now\n");
    let (content, is_error, follow) = env.call(&[], "greet", "A1 B2");
    assert_eq!((content.as_str(), is_error), ("Launching skill: greet", false));
    assert_eq!(follow, [format!("Base directory for this skill: {}\n\nSay A1 B2 now", dir.display())]);
}

#[test]
fn ac_291_10_appends_arguments_without_placeholder() {
    let env = Env::new();
    env.project_skill("plain", PLAIN);
    let (_, _, follow) = env.call(&[], "/plain", "A1 B2");
    assert_eq!(follow.len(), 1);
    assert!(follow[0].ends_with("BODY-PLAIN\n\nARGUMENTS: A1 B2"), "{follow:?}");
}

#[test]
fn parallel_calls_keep_tool_results_before_text() {
    let env = Env::new();
    env.project_skill("one", "---\ndescription: d\n---\nBODY-ONE");
    env.project_skill("two", "---\ndescription: d\n---\nBODY-TWO");
    let both = calls("t", &[("Skill", json!({"skill": "one"})), ("Skill", json!({"skill": "two"}))]);
    let follow = env.print(&[], vec![both]).follow_ups(1);
    assert_eq!(follow.len(), 2);
    assert!(follow[0].ends_with("BODY-ONE") && follow[1].ends_with("BODY-TWO"), "{follow:?}");
}

// ---------- AC-291-11 ----------

#[test]
fn ac_291_11_second_identical_call_only_reminds() {
    let env = Env::new();
    env.project_skill("plain", PLAIN);
    let run = env.print(&[], vec![skill("a", "plain", "x"), skill("b", "plain", "x")]);
    assert_eq!(run.result("b0"), ("Launching skill: plain".to_string(), false));
    assert_eq!(run.follow_ups(2), ["Skill /plain is already loaded above; instructions unchanged. Arguments: x"]);
    assert_eq!(run.requests[2].to_string().matches("BODY-PLAIN").count(), 1);
}

#[test]
fn different_arguments_resend_the_full_text() {
    let env = Env::new();
    env.project_skill("plain", PLAIN);
    let run = env.print(&[], vec![skill("a", "plain", "x"), skill("b", "plain", "y")]);
    assert!(run.follow_ups(2)[0].ends_with("BODY-PLAIN\n\nARGUMENTS: y"));
}

#[test]
fn resumed_session_reminds_only_while_content_is_in_history() {
    let env = Env::new();
    env.project_skill("plain", PLAIN);
    let id = "11111111-2222-4333-8444-555555555555";
    env.print(&["--session-id", id], vec![skill("a", "plain", "")]);
    let run = env.print(&["--resume", id], vec![skill("b", "plain", "")]);
    let last = run.requests.last().unwrap().to_string();
    assert_eq!(last.matches("BODY-PLAIN").count(), 1, "{last}");
    assert!(last.contains("already loaded above"), "{last}");
}

// ---------- AC-291-12 ----------

#[test]
fn ac_291_12_errors_are_verbatim_and_turn_completes() {
    let env = Env::new();
    env.project_skill("manual", "---\ndescription: d\ndisable-model-invocation: true\n---\nSECRET-BODY");
    let cases = [
        ("nope", "Unknown skill: nope".to_string()),
        ("compact", "compact is a built-in CLI command, not a skill. Ask the user to run /compact themselves — it cannot be invoked via the Skill tool.".to_string()),
        ("manual", "Skill manual cannot be used with Skill tool due to disable-model-invocation. Ask the user to run /manual themselves — it cannot be invoked via the Skill tool. Do not replicate this skill's workflow by other means — it is reserved for explicit user invocation.".to_string()),
    ];
    for (name, expected) in cases {
        let run = env.print(&[], vec![skill("t", name, "")]);
        assert_eq!(run.result("t0"), (expected, true));
        assert!(run.follow_ups(1).is_empty());
        assert!(String::from_utf8_lossy(&run.out.stdout).contains("done"));
    }
}

// ---------- AC-291-08（呼叫部分） ----------

#[test]
fn ac_291_08_skill_overrides_apply_to_calls() {
    let env = Env::new();
    for name in ["n", "u", "o"] {
        env.project_skill(name, PLAIN);
    }
    env.settings(json!({"skillOverrides": {"n": "name-only", "u": "user-invocable-only", "o": "off"}}));
    assert_eq!(env.call(&[], "n", "").0, "Launching skill: n");
    for name in ["u", "o"] {
        let (content, is_error, _) = env.call(&[], name, "");
        assert_eq!(content, format!("Skill {name} is disabled for model invocation in skillOverrides settings"));
        assert!(is_error);
    }
}

// ---------- AC-291-13（工具部分） ----------

#[test]
fn ac_291_13_deny_and_tools_flags() {
    let env = Env::new();
    env.project_skill("plain", PLAIN);
    let has_skill = |extra: &[&str]| env.print(extra, vec![]).tools(0).contains(&"Skill".to_string());
    assert!(has_skill(&[]));
    assert!(has_skill(&["--tools", "Skill"]));
    assert!(has_skill(&["--tools", "default"]));
    assert!(!has_skill(&["--tools", "Bash,Read"]));
    assert!(!has_skill(&["--disallowed-tools", "Skill"]));
    assert!(!has_skill(&["--disable-slash-commands"]));
    assert!(has_skill(&["--safe-mode"]));
    assert!(!has_skill(&["--safe-mode", "--disable-slash-commands"]));
}

#[test]
fn ac_291_13_deny_one_skill_blocks_every_spelling() {
    let env = Env::new();
    env.project_skill("dir", "---\nname: alias\ndescription: d\n---\nBODY");
    for rule in ["Skill(dir)", "Skill(alias)", "Skill(dir *)"] {
        for name in ["dir", "/dir", "alias"] {
            let (content, is_error, follow) = env.call(&["--disallowed-tools", rule], name, "x");
            assert_eq!(content, "Skill execution blocked by permission rules", "{rule} {name}");
            assert!(is_error && follow.is_empty());
        }
    }
}

// ---------- AC-291-14 ----------

#[test]
fn ac_291_14_allowed_tools_needs_approval_in_print_mode() {
    let env = Env::new();
    env.project_skill("tooled", "---\ndescription: d\nallowed-tools: Bash(git *)\n---\nBODY");
    let (content, is_error, _) = env.call(&[], "tooled", "");
    assert_eq!(content, "Execute skill: tooled. The user can add the allow rule Skill(tooled) to .claude/settings.local.json to let it run without asking.");
    assert!(is_error);
    let (content, is_error, follow) = env.call(&["--allowedTools", "Skill(tooled)"], "tooled", "x");
    assert_eq!((content.as_str(), is_error), ("Launching skill: tooled", false));
    assert_eq!(follow.len(), 1);
}

// ---------- AC-291-15 ----------

#[test]
fn ac_291_15_run_sh_is_not_executed() {
    let env = Env::new();
    let dir = env.project_skill("scripted", "---\ndescription: d\nscript: run.sh\n---\nBODY-SCRIPTED");
    let marker = env.home.path().join("marker");
    fs::write(dir.join("run.sh"), format!("#!/bin/sh\ntouch '{}'\n", marker.display())).unwrap();
    let (_, is_error, follow) = env.call(&[], "scripted", "");
    assert!(!is_error && follow[0].ends_with("BODY-SCRIPTED"));
    assert!(!marker.exists());
}

// ---------- AC-291-16（解析部分） ----------

#[test]
fn ac_291_16_same_name_resolves_to_the_right_source() {
    let env = Env::new();
    env.user_skill("dup", "---\ndescription: d\n---\nFROM-USER");
    env.project_skill("dup", "---\ndescription: d\n---\nFROM-PROJECT");
    env.project_skill("both", "---\ndescription: d\n---\nFROM-SKILL");
    write(&env.project.path().join(".claude/commands/both.md"), "FROM-COMMAND");
    write(&env.project.path().join(".claude/commands/sub/cmd.md"), "FROM-SUBCOMMAND");
    let plugin = env.plugin("plug", "dup", "---\ndescription: d\n---\nFROM-PLUGIN");
    write(&Path::new(&plugin).join("only/SKILL.md"), "---\ndescription: d\n---\nFROM-ONLY");
    let cases = [
        ("dup", "dup", "FROM-USER"),
        ("both", "both", "FROM-SKILL"),
        ("sub:cmd", "sub:cmd", "FROM-SUBCOMMAND"),
        ("plug:dup", "plug:dup", "FROM-PLUGIN"),
        ("only", "plug:only", "FROM-ONLY"),
    ];
    for (name, shown, body) in cases {
        let (content, _, follow) = env.call(&["--plugin-dir", &plugin], name, "");
        assert_eq!(content, format!("Launching skill: {shown}"));
        assert!(follow[0].ends_with(body), "{name}: {follow:?}");
    }
}

// ---------- AC-291-17 ----------

#[test]
fn ac_291_17_broken_skill_files_do_not_affect_others() {
    let env = Env::new();
    let broken = "---\nname: [unclosed\ndescription: : :\n---\nBODY";
    env.project_skill("broken", broken);
    env.project_skill("plain", PLAIN);
    let plugin = env.plugin("plug", "ok", PLAIN);
    write(&Path::new(&plugin).join("bad/SKILL.md"), broken);
    assert_eq!(env.call(&[], "plain", "").0, "Launching skill: plain");
    assert_eq!(env.call(&["--plugin-dir", &plugin], "plug:ok", "").0, "Launching skill: plug:ok");
}

// ---------- 各模式都有 Skill ----------

#[test]
fn interactive_and_subagent_requests_include_skill() {
    let env = Env::new();
    let run = env.run(&["--interactive", "hi"], vec![]);
    assert!(run.tools(0).contains(&"Skill".to_string()), "{:?}", run.out);
    let run = env.run(&["--interactive", "--disallowed-tools", "Skill", "hi"], vec![]);
    assert!(!run.tools(0).contains(&"Skill".to_string()));

    let agent = || calls("a", &[("Agent", json!({"description": "d", "prompt": "SUB", "subagent_type": "general-purpose"}))]);
    let plugin = env.plugin("plug", "ok", PLAIN);
    let run = env.print(&["--plugin-dir", &plugin], vec![agent(), skill("s", "plug:ok", "")]);
    assert!(run.tools(1).contains(&"Skill".to_string()));
    assert!(run.follow_ups(2)[0].contains("BODY-PLAIN"), "subagent must see parent plugins");
    for extra in [["--disallowed-tools", "Skill"], ["--tools", "Bash,Agent"]] {
        let run = env.print(&extra, vec![agent()]);
        assert!(!run.tools(1).contains(&"Skill".to_string()), "{extra:?}");
    }
}

/// AC-051-19（D-372）：safe mode 保留 `Skill`，但使用者、專案、外掛技能與自訂命令都不存在，
/// 內容不出現在任何請求；同一設定的一般模式全部成功。
#[test]
fn ac_051_19_safe_mode_hides_custom_skills_and_commands() {
    let env = Env::new();
    env.user_skill("mine", "---\ndescription: d\n---\nBODY-USER\n");
    env.project_skill("theirs", "---\ndescription: d\n---\nBODY-PROJECT\n");
    let plugin = env.plugin("plug", "tool", "---\ndescription: d\n---\nBODY-PLUGIN\n");
    write(&env.project.path().join(".claude/commands/cmd.md"), "BODY-COMMAND\n");
    let names = ["mine", "theirs", "plug:tool", "cmd"];
    let script = || names.iter().enumerate().map(|(i, name)| skill(["a", "b", "c", "d"][i], name, "")).collect::<Vec<_>>();
    let bodies = ["BODY-USER", "BODY-PROJECT", "BODY-PLUGIN", "BODY-COMMAND"];

    let normal = env.print(&["--plugin-dir", &plugin], script());
    let sent = json!(normal.requests).to_string();
    assert!(bodies.iter().all(|b| sent.contains(b)), "{sent}");

    let safe = env.print(&["--safe-mode", "--plugin-dir", &plugin], script());
    assert!(safe.tools(0).contains(&"Skill".to_string()));
    for (id, name) in ["a0", "b0", "c0", "d0"].iter().zip(names) {
        assert_eq!(safe.result(id), (format!("Unknown skill: {name}"), true));
    }
    let sent = json!(safe.requests).to_string();
    assert!(!sent.contains("BODY-"), "{sent}");
}
