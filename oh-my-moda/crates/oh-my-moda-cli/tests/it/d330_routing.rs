//! D-330（REQ-323 FR-323-12～15、17）：選用自訂供應商 `acme` 時，每個會送出模型請求的地方都送往 acme，不送 moda。
//!
//! moda 與 acme 各一個本機假伺服器，記錄所有請求（含 `GET /models`）。
//! 「沒有送出」的斷言都有對照：只把模型換成 moda 的名稱，moda 就會收到請求。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use crate::d330_support::{pong, text, tool, Answer, Stub};
use serde_json::{json, Value};
use std::time::Duration;

const ACME_KEY: &str = "FAKE-D330-ROUTE-ACME";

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
        let env = Self { sb: Sandbox::new(), moda: Stub::start(answer), acme: Stub::chat(answer) };
        let mut settings = json!({"providers": {"acme": {
            "apiKey": ACME_KEY, "baseURL": format!("http://127.0.0.1:{}/v1", env.acme.port)}}});
        settings.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        env.sb.settings(settings);
        env
    }

    /// 執行到結束。`envs` 的值為 `None` 時移除該變數。金鑰不得出現在輸出。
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
        assert!(!all.contains(ACME_KEY), "輸出含金鑰：{all}");
        Out { code: out.status.code(), all }
    }

    /// 結束碼 1、說明含 `reason`，兩邊都沒有收到請求。
    #[track_caller]
    fn assert_refused(&self, args: &[&str], envs: &[(&str, Option<&str>)], reason: &str) {
        let out = self.run(args, envs, "");
        assert_eq!(out.code, Some(1), "{args:?} {envs:?}：{}", out.all);
        assert!(out.all.contains(reason), "{args:?} {envs:?}：{}", out.all);
        assert_eq!((self.moda.hits(), self.acme.hits()), (0, 0), "{args:?} {envs:?}：{}", out.all);
    }
}

/// 第 1 列（AC-323-01）：以旗標、環境變數、設定檔選用，送到 acme，moda 收到 0 個請求。對照：選 `m1` 時相反。
#[test]
fn the_main_model_goes_to_its_provider() {
    for (model, custom) in [("acme/org/m1", true), ("m1", false)] {
        for source in ["flag", "env", "settings"] {
            let extra = if source == "settings" { json!({"model": model}) } else { json!({}) };
            let env = Env::new(pong, extra);
            let (args, envs): (&[&str], &[_]) = match source {
                "flag" => (&["--model", model, "-p", "hi"], &[]),
                "env" => (&["-p", "hi"], &[("OMMD_MODEL", Some(model))]),
                _ => (&["-p", "hi"], &[("OMMD_MODEL", None)]),
            };
            let out = env.run(args, envs, "");
            assert_eq!(out.code, Some(0), "{source}：{}", out.all);
            assert!(out.all.contains("PONG"), "{source}：{}", out.all);
            let (used, unused) = if custom { (&env.acme, &env.moda) } else { (&env.moda, &env.acme) };
            assert_eq!(used.models(), [if custom { "org/m1" } else { "m1" }], "{source}：{}", out.all);
            assert_eq!(unused.hits(), 0, "{source}：{}", out.all);
        }
    }
}

/// 請求的路徑、金鑰與 `User-Agent`；moda 的金鑰與自訂標頭都不送給 acme。
#[test]
fn the_request_uses_only_the_provider_settings() {
    let env = Env::new(pong, json!({}));
    let moda = [("OMMD_API_KEY", Some("FAKE-MODA-1")), ("MODA_API_KEY", Some("FAKE-MODA-2")), ("OMMD_CUSTOM_HEADERS", Some("X-Moda: FAKE-MODA-3"))];
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &moda, "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    let heads = env.acme.heads();
    let post = heads.iter().find(|head| head.starts_with("POST ")).unwrap().to_ascii_lowercase();
    assert!(post.starts_with("post /v1/chat/completions "), "{post}");
    assert!(post.contains(&format!("authorization: bearer {}", ACME_KEY.to_ascii_lowercase())), "{post}");
    assert!(post.contains("user-agent: ommd/"), "{post}");
    let all = heads.concat().to_ascii_lowercase();
    assert!(!all.contains("fake-moda") && !all.contains("test-fake-token") && !all.contains("x-moda"), "{all}");
}

/// AC-323-07、08：沒有金鑰時的處理。`remote` 不會連線：沒有金鑰就不送請求。
#[test]
fn a_missing_provider_key() {
    let env = Env::new(pong, json!({}));
    let local = format!("http://127.0.0.1:{}/v1", env.acme.port);
    let define = |url: &str, vars: Value| env.sb.settings(json!({"providers": {"acme": {"baseURL": url, "env": vars}}}));
    let args = ["--model", "acme/m1", "-p", "hi"];
    define("https://acme.invalid/v1", json!(["ACME_KEY", "ACME_OTHER"]));
    env.assert_refused(&args, &[], "no API key for provider 'acme': set ACME_KEY or ACME_OTHER");
    for (vars, value, sent) in [(json!([]), None, false), (json!(["ACME_KEY"]), None, false), (json!(["ACME_KEY"]), Some("FAKE-FROM-ENV"), true)] {
        define(&local, vars);
        let before = env.acme.hits();
        let out = env.run(&args, &[("ACME_KEY", value)], "");
        assert_eq!(out.code, Some(0), "{}", out.all);
        let heads = env.acme.heads()[before..].concat().to_ascii_lowercase();
        assert!(heads.contains("post /v1/chat/completions"), "{heads}");
        assert_eq!(heads.contains("authorization:"), sent, "{heads}");
        assert_eq!(heads.contains("bearer fake-from-env"), sent, "{heads}");
    }
    assert_eq!(env.moda.hits(), 0);
}

/// 第 2 列（AC-323-09）：沒有 moda 金鑰也能用 acme，分類器同樣送往 acme。對照：同一環境用 `stub` 會說沒有金鑰。
#[test]
fn a_custom_session_does_not_need_moda() {
    let answer: Answer = |body| {
        if is_classifier(body) {
            text("allow")
        } else if body.to_string().contains(r#""role":"tool""#) {
            text("DONE")
        } else {
            tool("bash", json!({"command": "sh -c 'touch marker'"}))
        }
    };
    let env = Env::new(answer, json!({}));
    let no_key = ("OMMD_AUTH_TOKEN", None);
    env.assert_refused(&["-p", "hi"], &[no_key], "no API key configured");
    let out = env.run(&["--permission-mode", "auto", "-p", "go"], &[no_key, ("OMMD_MODEL", Some("acme/m1"))], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(out.all.contains("DONE") && env.sb.ran("marker"), "{}", out.all);
    assert_eq!(env.acme.models(), ["m1", "m1", "m1"], "{}", out.all);
    assert_eq!(env.acme.posts().iter().filter(|body| is_classifier(body)).count(), 1, "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);
}

/// AC-323-25：走另一條建立路徑的 `agent-prompt`。
#[test]
fn agent_prompt_uses_the_provider() {
    let env = Env::new(pong, json!({"model": "acme/m1"}));
    let out = env.run(&["agent-prompt", "general-purpose", "hi"], &[("OMMD_MODEL", None)], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(!env.acme.models().is_empty() && env.acme.models().iter().all(|m| m == "m1"), "{}", out.all);
    assert_eq!(env.moda.hits(), 0, "{}", out.all);
}

/// 第 3 列：互動模式 `/model acme/m1` 還不能換供應商，也不查 moda 的清單。對照：`/model m1` 會查並換過去。
#[test]
fn slash_model_keeps_the_current_model() {
    let env = Env::new(pong, json!({}));
    let mut term = Term::start(&env.sb, env.moda.port, (120, 40), &["--prompt-suggestions", "false"]);
    let before = env.moda.hits();
    term.send("/model acme/m1\r");
    term.wait("不能換供應商的說明", |s| s.all().iter().any(|l| l.contains("switching to provider 'acme' during a session")));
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
    assert_eq!(env.acme.hits(), 0, "{}", out.all);
}

fn is_evaluator(body: &Value) -> bool {
    body.to_string().contains("Goal 完成條件評估器")
}

/// 第 5 列：goal 的評估模型是 `acme/m1` 時由 acme 評估。對照：`m2` 時由 moda 評估。
#[test]
fn goal_evaluation_uses_the_chosen_provider() {
    let answer: Answer = |body| if is_evaluator(body) { text("Met：ok") } else { text("PONG") };
    for (evaluator, on_moda, on_acme) in [("acme/m1", vec![], vec!["m1"]), ("m2", vec!["m2"], vec![])] {
        let env = Env::new(answer, json!({}));
        let args = ["--interactive", "--prompt-suggestions", "false"];
        let out = env.run(&args, &[("OMMD_DEFAULT_HAIKU_MODEL", Some(evaluator))], "/goal D330-CONDITION\n/exit\n");
        let (evaluations, turns): (Vec<Value>, Vec<Value>) = env.moda.posts().into_iter().partition(is_evaluator);
        let models: Vec<&str> = evaluations.iter().map(|b| b["model"].as_str().unwrap()).collect();
        assert_eq!(models, on_moda, "{evaluator}：{}", out.all);
        assert_eq!(env.acme.models(), on_acme, "{evaluator}：{}", out.all);
        assert!(env.acme.posts().iter().all(is_evaluator), "{evaluator}：{}", out.all);
        assert!(!turns.is_empty() && turns.iter().all(|b| b["model"] == "stub"), "{evaluator}：{}", out.all);
    }
}

/// 第 6 列：子代理指定 `acme/m1` 時送往 acme，結果回到主會話。對照：`m2` 時送往 moda。
#[test]
fn a_subagent_uses_the_chosen_provider() {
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
    for (model, on_moda, on_acme) in [("acme/m1", vec!["stub", "stub"], vec!["m1"]), ("m2", vec!["stub", "m2", "stub"], vec![])] {
        let env = Env::new(answer, json!({}));
        let agents = json!({"reviewer": {"description": "d", "prompt": "D330-SUBAGENT", "model": model}}).to_string();
        let out = env.run(&["-p", "go", "--agents", &agents], &[], "");
        assert_eq!((env.moda.models(), env.acme.models()), (names(&on_moda), names(&on_acme)), "{model}：{}", out.all);
        let last = env.moda.posts().last().unwrap().to_string();
        assert!(last.contains("SUB-DONE"), "{model}：{last}");
    }
}

fn names(models: &[&str]) -> Vec<String> {
    models.iter().map(|m| m.to_string()).collect()
}

fn is_classifier(body: &Value) -> bool {
    body.to_string().contains("You are a permission classifier")
}

/// 第 7 列：分類器模型的供應商停用時工具不執行，也不改用 moda 判定。對照：可用的 `acme/m1` 與 `m2` 允許後執行。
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
    let disabled = json!({"providers": {"acme": {"apiKey": ACME_KEY}}});
    for (classifier, extra, on_moda, on_acme) in [
        ("acme/m1", disabled, vec![], vec![]),
        ("acme/m1", json!({}), vec![], vec!["m1"]),
        ("m2", json!({}), vec!["m2"], vec![]),
    ] {
        let env = Env::new(answer, extra);
        let envs = [("CLAUDE_CODE_AUTO_MODE_MODEL", Some(classifier))];
        let out = env.run(&["--permission-mode", "auto", "-p", "go"], &envs, "");
        let asked: Vec<Value> = env.moda.posts().into_iter().filter(is_classifier).collect();
        let models: Vec<&str> = asked.iter().map(|b| b["model"].as_str().unwrap()).collect();
        assert_eq!(models, on_moda, "{classifier}：{}", out.all);
        assert_eq!(env.acme.models(), on_acme, "{classifier}：{}", out.all);
        assert_eq!(env.sb.ran("marker"), !(on_moda.is_empty() && on_acme.is_empty()), "{classifier}：{}", out.all);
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
