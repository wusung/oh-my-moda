//! D-411：送出模型請求前的單一把關——被 `deniedModels` 封鎖的模型一律不送出。
//!
//! 每個入口跑兩次，只改封鎖的名稱：封鎖目標時假伺服器收不到該模型；改封鎖 `m2` 時收得到。
//! 隔離 HOME、127.0.0.1 假伺服器、假金鑰；managed 設定是沙盒內的檔案。

use crate::d217_support::Sandbox;
use crate::d330_support::{pong, text, tool, Answer, Stub};
use serde_json::{json, Value};
use std::process::Stdio;

struct World {
    sb: Sandbox,
    moda: Stub,
    acme: Stub,
}

impl World {
    fn new(answer: Answer, extra: Value, denied: &str) -> Self {
        let w = Self { sb: Sandbox::new(), moda: Stub::start(answer), acme: Stub::chat(pong) };
        let list = ["stub", "m1", "m2", "ok", "Opus 5.5", "Opus 5"].map(|id| json!({"id": id}));
        w.moda.set_models(200, json!({"data": list}));
        let mut settings = json!({"providers": {"acme": {
            "apiKey": "FAKE-D411-ACME", "baseURL": format!("http://127.0.0.1:{}/v1", w.acme.port)}}});
        settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        w.sb.settings(settings);
        w.deny(json!({"deniedModels": [denied]}));
        w
    }

    fn deny(&self, managed: Value) {
        std::fs::write(self.sb.path("managed.json"), managed.to_string()).unwrap();
    }

    /// `envs` 的值為 `None` 時移除該變數。
    fn run(&self, args: &[&str], envs: &[(&str, Option<&str>)]) -> String {
        let mut cmd = self.sb.command(self.moda.port, args);
        for (name, value) in envs {
            match value {
                Some(value) => cmd.env(name, value),
                None => cmd.env_remove(name),
            };
        }
        let out = cmd.stdin(Stdio::null()).output().unwrap();
        String::from_utf8_lossy(&out.stderr).into_owned()
    }

    fn sent(&self) -> Vec<String> {
        [self.moda.models(), self.acme.models()].concat()
    }
}

struct Case<'a> {
    answer: Answer,
    extra: Value,
    args: &'a [&'a str],
    envs: &'a [(&'a str, Option<&'a str>)],
    /// 要封鎖、也是對照組應該送出的模型。
    target: &'a str,
}

impl Default for Case<'_> {
    fn default() -> Self {
        Self { answer: pong, extra: json!({}), args: &["-p", "hi"], envs: &[], target: "m1" }
    }
}

#[track_caller]
fn check(case: Case) {
    for denied in [case.target, "m2"] {
        let w = World::new(case.answer, case.extra.clone(), denied);
        let stderr = w.run(case.args, case.envs);
        let sent = w.sent().iter().filter(|m| *m == case.target).count();
        assert_eq!(sent > 0, denied != case.target, "封鎖 {denied}：送出 {:?}\n{stderr}", w.sent());
    }
}

#[test]
fn d411_custom_default_from_the_environment() {
    check(Case { envs: &[("OMMD_MODEL", Some("acme/m1"))], ..Case::default() });
    check(Case { envs: &[("OMMD_MODEL", None), ("ANTHROPIC_MODEL", Some("acme/m1"))], ..Case::default() });
    check(Case { envs: &[("OMMD_MODEL", None)], extra: json!({"env": {"OMMD_MODEL": "acme/m1"}}), ..Case::default() });
    let alias = [("OMMD_MODEL", Some("opus")), ("OMMD_DEFAULT_OPUS_MODEL", Some("acme/m1"))];
    check(Case { envs: &alias, ..Case::default() });
}

/// 改道選到的條目（`first_available`）只被裸名封鎖。
#[test]
fn d411_enforced_reroute() {
    for denied in ["m1", "m2"] {
        let w = World::new(pong, json!({}), denied);
        w.deny(json!({"availableModels": ["acme/m1"], "enforceAvailableModels": true, "deniedModels": [denied]}));
        let stderr = w.run(&["-p", "hi"], &[]);
        assert_eq!(w.sent().contains(&"m1".to_string()), denied == "m2", "{:?}\n{stderr}", w.sent());
    }
}

#[test]
fn d411_moda_prefix() {
    check(Case { args: &["--model", "moda/m1", "-p", "hi"], ..Case::default() });
}

#[test]
fn d411_model_override_target() {
    check(Case { args: &["--model", "ok", "-p", "hi"], extra: json!({"modelOverrides": {"ok": "m1"}}), ..Case::default() });
}

/// 分類器被允許時回 `allow`；其他請求先要求執行指令。
fn approve(body: &Value) -> (u16, Value) {
    let raw = body.to_string();
    if raw.contains("permission classifier") {
        text("allow")
    } else if raw.contains("tool_result") {
        text("done")
    } else {
        tool("bash", json!({"command": "sh -c 'touch ran'"}))
    }
}

#[test]
fn d411_a_denied_classifier_never_lets_the_tool_run() {
    for denied in ["m1", "m2"] {
        let w = World::new(approve, json!({}), denied);
        let stderr = w.run(&["--permission-mode", "auto", "-p", "go"], &[("CLAUDE_CODE_AUTO_MODE_MODEL", Some("m1"))]);
        assert_eq!(w.moda.models().contains(&"m1".to_string()), denied == "m2", "{stderr}");
        assert_eq!(w.sb.ran("ran"), denied == "m2", "{stderr}");
    }
}

fn flag_opus(body: &Value) -> (u16, Value) {
    if body["model"] == "Opus 5.5" {
        (400, json!([{"type": "text", "text": "cryptanalysis safeguard"}]))
    } else {
        pong(body)
    }
}

#[test]
fn d411_safeguard_alternative() {
    let envs = [("OMMD_MODEL", None)];
    check(Case { answer: flag_opus, args: &["--model", "Opus 5.5", "-p", "hi"], envs: &envs, target: "Opus 5", ..Case::default() });
}

const AGENT: &str = "---\nname: a1\ndescription: probe\nmodel: m1\n---\nprobe agent\n";

fn write_agent(w: &World) -> std::path::PathBuf {
    let dir = w.sb.path("home/.claude/agents");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a1.md");
    std::fs::write(&path, AGENT).unwrap();
    path
}

#[test]
fn d411_agent_model_when_the_model_list_fails() {
    for denied in ["m1", "m2"] {
        let w = World::new(pong, json!({}), denied);
        write_agent(&w);
        w.moda.set_models(500, json!({"error": "x"}));
        let stderr = w.run(&["-p", "hi", "--agent", "a1"], &[("OMMD_MODEL", None)]);
        assert_eq!(w.sent().contains(&"m1".to_string()), denied == "m2", "{:?}\n{stderr}", w.sent());
    }
}

#[test]
fn d411_continue_after_the_agent_was_deleted() {
    for denied in ["m1", "m2"] {
        let w = World::new(pong, json!({}), "none");
        let agent = write_agent(&w);
        let envs = [("OMMD_MODEL", None)];
        let setup = w.run(&["-p", "hi", "--agent", "a1"], &envs);
        assert_eq!(w.sent(), ["m1"], "{setup}");
        std::fs::remove_file(agent).unwrap();
        w.deny(json!({"deniedModels": [denied]}));
        let stderr = w.run(&["-p", "again", "--continue"], &envs);
        assert_eq!(w.sent().len() > 1, denied == "m2", "{:?}\n{stderr}", w.sent());
    }
}

#[test]
fn d411_fallback_with_the_moda_prefix() {
    fn overloaded(body: &Value) -> (u16, Value) {
        if body["model"] == "stub" {
            (529, json!([{"type": "text", "text": "overloaded"}]))
        } else {
            pong(body)
        }
    }
    let envs = [("CLAUDE_CODE_MAX_RETRIES", Some("1"))];
    check(Case { answer: overloaded, extra: json!({"fallbackModel": ["moda/m1"]}), envs: &envs, ..Case::default() });
}

#[test]
fn d411_agent_tool_alias() {
    /// 子代理（模型為 `m1`）直接回覆；主對話先呼叫 Agent 工具。
    fn delegate(body: &Value) -> (u16, Value) {
        if body["model"] == "m1" || body.to_string().contains("tool_result") {
            text("done")
        } else {
            tool("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "general-purpose", "model": "opus"}))
        }
    }
    let envs = [("OMMD_DEFAULT_OPUS_MODEL", Some("m1"))];
    check(Case { answer: delegate, args: &["--dangerously-skip-permissions", "-p", "go"], envs: &envs, ..Case::default() });
}

#[test]
fn d411_auto_mode_critique() {
    let rules = json!({"autoMode": {"allow": [{"label": "d411:test", "tool": "bash", "pattern": "echo *"}]}});
    check(Case { extra: rules, args: &["auto-mode", "critique", "--model", "m1"], ..Case::default() });
}

/// 伺服器結束時一併收掉。
#[cfg(unix)]
struct Server(std::process::Child);

#[cfg(unix)]
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(unix)]
#[test]
fn d411_remote_control() {
    use crate::sa047_remote_control_reply::unique_loopback;
    use std::net::{TcpListener, TcpStream};
    for denied in ["m1", "m2"] {
        let w = World::new(pong, json!({}), denied);
        let addr = TcpListener::bind(format!("{}:0", unique_loopback())).unwrap().local_addr().unwrap().to_string();
        let mut server = w.sb.command(w.moda.port, &["--remote-control"]);
        server.env("OMMD_MODEL", "m1").env("OMMD_REMOTE_KEYS", "d411-key").env("OMMD_REMOTE_BIND", &addr);
        server.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let _server = Server(server.spawn().unwrap());
        let start = std::time::Instant::now();
        while TcpStream::connect(&addr).is_err() {
            assert!(start.elapsed().as_secs() < 30, "伺服器沒有啟動");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let mut client = w.sb.command(w.moda.port, &["--remote-control-client", &addr, "-p", "hi"]);
        let out = client.env("OMMD_REMOTE_KEY", "d411-key").stdin(Stdio::null()).output().unwrap();
        assert!(String::from_utf8_lossy(&out.stdout).contains("Connected"), "{out:?}");
        assert_eq!(w.moda.models().contains(&"m1".to_string()), denied == "m2", "{:?}", w.moda.models());
    }
}

/// `moda/m1` 與 `m1` 是同一個模型；自訂供應商的 `acme/m1` 不是。
#[test]
fn d411_a_denied_moda_name_covers_the_bare_name() {
    for (denied, model, sent) in [("moda/m1", "m1", false), ("moda/m2", "m1", true), ("moda/m1", "acme/m1", true)] {
        let w = World::new(pong, json!({}), denied);
        let stderr = w.run(&["-p", "hi"], &[("OMMD_MODEL", Some(model))]);
        assert_eq!(w.sent().contains(&"m1".to_string()), sent, "封鎖 {denied}、選 {model}：{:?}\n{stderr}", w.sent());
    }
}
