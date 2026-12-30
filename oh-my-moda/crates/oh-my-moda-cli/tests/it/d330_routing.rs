//! D-330（REQ-323 第 1a 批）：選用自訂供應商 `acme` 時，每個會送出模型請求的地方都不得改送 moda。
//!
//! moda 與 acme 各一個本機假伺服器，記錄所有請求（含 `GET /models`）。
//! 「沒有送出」的斷言都有對照：只把模型換成 moda 的名稱，moda 就會收到請求。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const UNSUPPORTED: &str = "provider 'acme' is not supported yet (model 'acme/m1')";
const ACME_KEY: &str = "FAKE-D330-ROUTE-ACME";

/// 依請求本文回覆（狀態碼, content）。
type Answer = fn(&Value) -> (u16, Value);

fn text(t: &str) -> (u16, Value) {
    (200, json!([{"type": "text", "text": t}]))
}

fn tool(name: &str, input: Value) -> (u16, Value) {
    (200, json!([{"type": "tool_use", "id": "toolu_1", "name": name, "input": input}]))
}

fn pong(_: &Value) -> (u16, Value) {
    text("PONG")
}

struct Stub {
    port: u16,
    /// 每個請求的請求行與本文；沒有本文時為 `null`。
    log: Arc<Mutex<Vec<(String, Value)>>>,
}

impl Stub {
    fn start(answer: Answer) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let stub = Self { port: listener.local_addr().unwrap().port(), log: Arc::default() };
        let log = Arc::clone(&stub.log);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                std::thread::spawn(move || serve(stream, &log, answer));
            }
        });
        stub
    }

    fn hits(&self) -> usize {
        self.log.lock().unwrap().len()
    }

    /// 模型請求的本文，依收到的順序。
    fn posts(&self) -> Vec<Value> {
        self.log.lock().unwrap().iter().filter(|(line, _)| line.starts_with("POST ")).map(|(_, body)| body.clone()).collect()
    }

    fn models(&self) -> Vec<String> {
        self.posts().iter().map(|body| body["model"].as_str().unwrap_or_default().to_string()).collect()
    }
}

fn read_request(stream: &mut TcpStream) -> Option<(String, Value)> {
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).into_owned();
        let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
        if buf.len() >= pos + 4 + len.unwrap_or(0usize) {
            let line = head.lines().next().unwrap_or_default().to_string();
            return Some((line, serde_json::from_slice(&buf[pos + 4..]).unwrap_or_default()));
        }
    }
}

fn serve(mut stream: TcpStream, log: &Mutex<Vec<(String, Value)>>, answer: Answer) {
    let Some((line, body)) = read_request(&mut stream) else { return };
    let (status, reply) = if line.starts_with("GET ") {
        (200, json!({"data": [{"id": "stub"}, {"id": "m1"}, {"id": "m2"}]}))
    } else {
        let (status, content) = answer(&body);
        let stop = if content[0]["type"] == "tool_use" { "tool_use" } else { "end_turn" };
        (status, json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
            "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}}))
    };
    log.lock().unwrap().push((line, body));
    let reply = reply.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

struct Out {
    code: Option<i32>,
    /// stdout 與 stderr。
    all: String,
}

struct Env {
    sb: Sandbox,
    moda: Stub,
    acme: Stub,
}

impl Env {
    /// 使用者設定檔定義了 `acme`，另加上 `extra` 的鍵。
    fn new(answer: Answer, extra: Value) -> Self {
        let env = Self { sb: Sandbox::new(), moda: Stub::start(answer), acme: Stub::start(pong) };
        let mut settings = json!({"providers": {"acme": {
            "apiKey": ACME_KEY, "baseURL": format!("http://127.0.0.1:{}/v1", env.acme.port)}}});
        settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        env.sb.settings(settings);
        env
    }

    /// 執行到結束。`envs` 的值為 `None` 時移除該變數。acme 一律不得收到請求，金鑰也不得出現在輸出。
    #[track_caller]
    fn run(&self, args: &[&str], envs: &[(&str, Option<&str>)], stdin: &str) -> Out {
        let mut cmd = self.sb.command(self.moda.port, args);
        cmd.env("CLAUDE_CODE_MAX_RETRIES", "1");
        for (name, value) in envs {
            match value {
                Some(value) => cmd.env(name, value),
                None => cmd.env_remove(name),
            };
        }
        let out = assert_cmd::Command::from_std(cmd).write_stdin(stdin).timeout(Duration::from_secs(60)).output().unwrap();
        let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert_eq!(self.acme.hits(), 0, "acme 不得收到請求：{all}");
        assert!(!all.contains(ACME_KEY), "輸出含金鑰：{all}");
        Out { code: out.status.code(), all }
    }

    /// 結束碼 1、說明含 `reason`，兩邊都沒有收到請求。
    #[track_caller]
    fn assert_refused(&self, args: &[&str], envs: &[(&str, Option<&str>)], reason: &str) {
        let out = self.run(args, envs, "");
        assert_eq!(out.code, Some(1), "{args:?} {envs:?}：{}", out.all);
        assert!(out.all.contains(reason), "{args:?} {envs:?}：{}", out.all);
        assert_eq!(self.moda.hits(), 0, "{args:?} {envs:?}：{}", out.all);
    }
}

/// 第 1 列：以旗標、環境變數、設定檔選用。對照：同樣的方式選 `m1`，moda 收到請求。
#[test]
fn main_model_is_not_sent_to_moda() {
    for (model, refused) in [("acme/m1", true), ("m1", false)] {
        for source in ["flag", "env", "settings"] {
            let extra = if source == "settings" { json!({"model": model}) } else { json!({}) };
            let env = Env::new(pong, extra);
            let (args, envs): (&[&str], &[_]) = match source {
                "flag" => (&["--model", model, "-p", "hi"], &[]),
                "env" => (&["-p", "hi"], &[("OMMD_MODEL", Some(model))]),
                _ => (&["-p", "hi"], &[("OMMD_MODEL", None)]),
            };
            if refused {
                env.assert_refused(args, envs, UNSUPPORTED);
            } else {
                let out = env.run(args, envs, "");
                assert_eq!((out.code, env.moda.models()), (Some(0), vec!["m1".to_string()]), "{source}：{}", out.all);
            }
        }
    }
}

/// 第 2 列：沒有 moda 金鑰時，錯誤仍是尚未支援。對照：同一環境用 `stub` 會說沒有金鑰。
#[test]
fn a_missing_moda_key_does_not_hide_the_reason() {
    let env = Env::new(pong, json!({}));
    let no_key = ("OMMD_AUTH_TOKEN", None);
    env.assert_refused(&["--model", "acme/m1", "-p", "hi"], &[no_key], UNSUPPORTED);
    env.assert_refused(&["-p", "hi"], &[no_key, ("OMMD_MODEL", Some("acme/m1"))], UNSUPPORTED);
    env.assert_refused(&["-p", "hi"], &[no_key], "no API key configured");
}

/// 第 3 列：互動模式 `/model acme/m1` 不查 moda 的清單，也不換模型。對照：`/model m1` 會查並換過去。
#[test]
fn slash_model_keeps_the_current_model() {
    let env = Env::new(pong, json!({}));
    let mut term = Term::start(&env.sb, env.moda.port, (120, 40), &["--prompt-suggestions", "false"]);
    let before = env.moda.hits();
    term.send("/model acme/m1\r");
    term.wait("尚未支援的說明", |s| s.all().iter().any(|l| l.contains("provider 'acme' is not supported yet")));
    assert_eq!(env.moda.hits(), before, "不得查詢 moda 的模型清單");
    term.send("hello\r");
    term.wait_done(1);
    assert_eq!(env.moda.models(), ["stub"]);
    let before = env.moda.hits();
    term.send("/model m1\r");
    term.wait("換模型", |s| s.all().iter().any(|l| l.contains("Model switched to m1")));
    assert!(env.moda.hits() > before);
    term.send("again\r");
    term.wait_done(2);
    assert_eq!(env.moda.models(), ["stub", "m1"]);
    assert_eq!(env.acme.hits(), 0);
}

/// 第 4 列：備援清單中的 `acme/m1` 略過，由 `m2` 回答。
#[test]
fn fallback_skips_the_custom_provider() {
    let answer: Answer = |body| if body["model"] == "stub" { (500, json!([])) } else { text("FROM-M2") };
    let env = Env::new(answer, json!({"fallbackModel": ["acme/m1", "m2"]}));
    let out = env.run(&["-p", "hi"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(out.all.contains("FROM-M2"), "{}", out.all);
    let mut models = env.moda.models();
    models.dedup();
    assert_eq!(models, ["stub", "m2"], "{}", out.all);
}

fn is_evaluator(body: &Value) -> bool {
    body.to_string().contains("Goal 完成條件評估器")
}

/// 第 5 列：goal 的評估模型是 `acme/m1` 時不改用 moda。對照：`m2` 時 moda 收到評估請求。
#[test]
fn goal_evaluation_is_not_sent_to_moda() {
    let answer: Answer = |body| if is_evaluator(body) { text("Met：ok") } else { text("PONG") };
    for (evaluator, expected) in [("acme/m1", vec![]), ("m2", vec!["m2"])] {
        let env = Env::new(answer, json!({}));
        let args = ["--interactive", "--prompt-suggestions", "false"];
        let out = env.run(&args, &[("OMMD_DEFAULT_HAIKU_MODEL", Some(evaluator))], "/goal D330-CONDITION\n/exit\n");
        let (evaluations, turns): (Vec<Value>, Vec<Value>) = env.moda.posts().into_iter().partition(is_evaluator);
        let models: Vec<&str> = evaluations.iter().map(|b| b["model"].as_str().unwrap()).collect();
        assert_eq!(models, expected, "{evaluator}：{}", out.all);
        assert!(!turns.is_empty() && turns.iter().all(|b| b["model"] == "stub"), "{evaluator}：{}", out.all);
    }
}

/// 第 6 列：子代理指定 `acme/m1` 時回錯誤給主會話。對照：`m2` 時子代理送出請求。
#[test]
fn subagent_is_not_sent_to_moda() {
    let answer: Answer = |body| {
        let raw = body.to_string();
        if raw.contains("D330-SUBAGENT") {
            text("SUB-DONE")
        } else if raw.contains("tool_result") {
            text("MAIN-DONE")
        } else {
            tool("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "reviewer"}))
        }
    };
    for (model, expected) in [("acme/m1", vec!["stub", "stub"]), ("m2", vec!["stub", "m2", "stub"])] {
        let env = Env::new(answer, json!({}));
        let agents = json!({"reviewer": {"description": "d", "prompt": "D330-SUBAGENT", "model": model}}).to_string();
        let out = env.run(&["-p", "go", "--agents", &agents], &[], "");
        assert_eq!(env.moda.models(), expected, "{model}：{}", out.all);
        let last = env.moda.posts().last().unwrap().to_string();
        assert_eq!(last.contains("provider 'acme' is not supported yet"), model == "acme/m1", "{model}：{last}");
        assert_eq!(last.contains("SUB-DONE"), model == "m2", "{model}：{last}");
    }
}

fn is_classifier(body: &Value) -> bool {
    body.to_string().contains("You are a permission classifier")
}

/// 第 7 列：分類器模型是 `acme/m1` 時工具不執行，也不改用 moda 判定。對照：`m2` 允許後執行。
#[test]
fn classifier_failure_does_not_allow_the_tool() {
    let answer: Answer = |body| {
        if is_classifier(body) {
            text("allow")
        } else if body.to_string().contains("tool_result") {
            text("done")
        } else {
            tool("bash", json!({"command": "sh -c 'touch marker'"}))
        }
    };
    for (classifier, expected) in [("acme/m1", vec![]), ("m2", vec!["m2"])] {
        let env = Env::new(answer, json!({}));
        let envs = [("CLAUDE_CODE_AUTO_MODE_MODEL", Some(classifier))];
        let out = env.run(&["--permission-mode", "auto", "-p", "go"], &envs, "");
        let asked: Vec<Value> = env.moda.posts().into_iter().filter(is_classifier).collect();
        let models: Vec<&str> = asked.iter().map(|b| b["model"].as_str().unwrap()).collect();
        assert_eq!(models, expected, "{classifier}：{}", out.all);
        assert_eq!(env.sb.ran("marker"), classifier == "m2", "{classifier}：{}", out.all);
    }
}

/// 第 8 列：定義無效而停用的供應商，說明停用原因。
#[test]
fn a_disabled_provider_reports_why() {
    let env = Env::new(pong, json!({"providers": {"acme": {"apiKey": ACME_KEY}}}));
    for (args, envs) in [
        (&["--model", "acme/m1", "-p", "hi"][..], &[][..]),
        (&["-p", "hi"], &[("OMMD_MODEL", Some("acme/m1"))]),
    ] {
        env.assert_refused(args, envs, "provider 'acme' is disabled: ");
    }
}

/// 第 9 列（AC-323-41）：自訂供應商的模型名稱含 `#`。
#[test]
fn a_hash_in_the_model_name_is_an_error() {
    let env = Env::new(pong, json!({}));
    env.assert_refused(&["--model", "acme/m1#high", "-p", "hi"], &[], "`#`");
    env.assert_refused(&["-p", "hi"], &[("OMMD_MODEL", Some("acme/m1#high"))], "`#`");
}

/// 第 10 列（NFR-323-03）：沒有定義供應商時，整個名稱照舊送往 moda。
#[test]
fn without_providers_the_whole_name_goes_to_moda() {
    let mut requests = Vec::new();
    for extra in [json!({"providers": {}}), json!({})] {
        let env = Env::new(pong, json!({}));
        env.sb.settings(extra);
        let out = env.run(&["-p", "hi"], &[("OMMD_MODEL", Some("acme/m1"))], "");
        assert_eq!(out.code, Some(0), "{}", out.all);
        let posts = env.moda.posts();
        assert_eq!(posts.len(), 1, "{}", out.all);
        requests.push(["model", "max_tokens", "thinking", "tools", "stream"].map(|key| posts[0][key].clone()));
    }
    assert_eq!(requests[0][0], "acme/m1");
    assert_eq!(requests[0], requests[1]);
}

/// 第 11 列：定義 `acme` 後，`moda/m1` 與 `m1` 都以 `m1` 送往 moda。
#[test]
fn the_moda_prefix_is_removed() {
    for model in ["moda/m1", "m1"] {
        for (args, envs) in [
            (&["--model", model, "-p", "hi"][..], &[][..]),
            (&["-p", "hi"], &[("OMMD_MODEL", Some(model))]),
        ] {
            let env = Env::new(pong, json!({}));
            let out = env.run(args, envs, "");
            assert_eq!((out.code, env.moda.models()), (Some(0), vec!["m1".to_string()]), "{args:?} {envs:?}：{}", out.all);
        }
    }
}
