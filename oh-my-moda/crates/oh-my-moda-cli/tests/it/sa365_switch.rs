//! SA-365 3d：會話恢復、工具呼叫 id 可攜式整合測試（REQ-323 FR-323-16、23、28）。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d330_support::{Env, pong, text};
use serde_json::{json, Value};
use uuid::Uuid;

fn answer(body: &Value) -> (u16, Value) {
    let last = body
        ["messages"]
        .as_array()
        .and_then(|m| m.last())
        .map(Value::to_string)
        .unwrap_or_default();
    if body.to_string().contains("<summary>") {
        text("<summary>SUMMARY-365</summary>")
    } else if last.contains("tool_result") || last.contains(r#""role":"tool""#) {
        text("STEP-DONE")
    } else if last.contains("USE-TOOL") {
        (
            200,
            json!([
                {"type": "tool_use", "id": "toolu_moda", "chat_id": "functions.Read:0", "name": "read", "input": {"path": "note.txt"}},
                {"type": "thinking", "thinking": "T", "signature": "SIG-MODA-0123456789"}
            ]),
        )
    } else {
        text("PONG")
    }
}

fn acme_post_count(env: &Env) -> usize {
    env.acme.posts().len()
}

fn acme_posts(env: &Env) -> Vec<String> {
    env.acme.posts().iter().map(|b| b.to_string()).collect()
}

#[test]
fn ac22_history_is_converted_when_the_provider_changes() {
    let env = Env::new(answer, json!({}));
    env.acme.set_models(200, json!({"data": [{"id": "m1"}]}));
    let mut term = Term::start(&env.sb, env.moda.port, (120, 40), &["--prompt-suggestions", "false"]);

    // 第一回合：moda，含 thinking 簽章與工具呼叫的歷史。
    term.send("USE-TOOL one\r");
    term.wait_done(1);
    assert!(
        env.moda.posts().iter().any(|b| b.to_string().contains("SIG-MODA-0123456789")),
        "moda 應收到含簽章的歷史：{:?}",
        acme_posts(&env)
    );

    // 換到 acme。
    term.send("/model acme/m1\r");
    term.wait("切換到 acme", |s| {
        s.all().iter().any(|l| l.contains("Model switched to acme/m1"))
            && s.all().iter().any(|l| l.contains("the conversation is now sent to provider 'acme'"))
    });

    // 第二回合：acme，收到 USE-TOOL one 與 STEP-DONE，不含簽章，2 個 POST。
    term.send("USE-TOOL two\r");
    term.wait_done(2);
    let posts: Vec<String> = env.acme.posts().iter().map(|b| b.to_string()).collect();
    assert_eq!(posts.len(), 2, "acme 應收到 2 個 POST：{posts:?}");
    assert!(
        posts.iter().any(|p| p.contains("USE-TOOL one") && p.contains("STEP-DONE")),
        "acme 應收到先前的對話：{posts:?}"
    );
    assert!(!posts.iter().any(|p| p.contains("SIG-MODA")), "acme 不應收到簽章：{posts:?}");

    // 再換回 stub（moda）：id 經過可攜式整理。
    term.send("/model stub\r");
    term.wait("切換回 stub", |s| s.all().iter().any(|l| l.contains("Model switched to stub")));
    term.send("three\r");
    term.wait_done(3);
    let moda_last = env.moda.posts().last().unwrap().clone();
    assert!(
        moda_last.to_string().contains("functions_x2e_Read_x3a_0"),
        "moda 應收到經整理的 id：{moda_last}"
    );
    assert!(
        !moda_last.to_string().contains("functions.Read:0"),
        "moda 不應收到原始 id：{moda_last}"
    );
    let ids = |kind: &str, key: &str| -> Vec<String> {
        let messages = moda_last["messages"].as_array().unwrap();
        let blocks = messages
            .iter()
            .filter_map(|m| m["content"].as_array())
            .flatten();
        blocks
            .filter(|b| b["type"] == kind)
            .map(|b| b[key].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(
        ids("tool_use", "id"),
        ["toolu_moda", "functions_x2e_Read_x3a_0"],
        "{moda_last}"
    );
    assert_eq!(
        ids("tool_result", "tool_use_id"),
        ids("tool_use", "id"),
        "{moda_last}"
    );

    // 會話檔仍保留原始 id。
    let transcript = std::fs::read_to_string(env.sb.transcript()).unwrap();
    assert!(transcript.contains("functions.Read:0"), "會話檔應保留原始 id：{transcript}");
}

#[test]
fn ac24_resuming_without_the_provider_is_an_error() {
    let session_id = Uuid::new_v4();
    let env = Env::new(answer, json!({}));
    let agents = json!({"rev": {"description": "d", "prompt": "P", "model": "acme/m1"}}).to_string();
    let out = env.run(
        &[
            "--agents",
            &agents,
            "--agent",
            "rev",
            "--session-id",
            &session_id.to_string(),
            "-p",
            "hi",
        ],
        &[],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.acme.posts().len(), 1, "{}", out.all);

    let record = env.sb.path(&format!("sessions/{session_id}.json"));
    let record_text = std::fs::read_to_string(&record).unwrap();
    let record: Value = serde_json::from_str(&record_text).unwrap();
    assert_eq!(record["agent_provider"], "acme", "{record_text}");

    // 移除 acme。
    env.sb.settings(json!({}));
    let moda_before = env.moda.hits();
    let acme_before = env.acme.hits();

    let out = env.run(
        &["--resume", &session_id.to_string(), "-p", "again"],
        &[],
        "",
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert!(out.all.contains("provider 'acme' is no longer defined"), "{}", out.all);
    assert!(out.all.contains("--model"), "{}", out.all);
    assert_eq!(env.moda.hits(), moda_before, "{}", out.all);
    assert_eq!(env.acme.hits(), acme_before, "{}", out.all);

    // 對照：給 --model stub → 成功，moda 收到 1 個 POST。
    let before = env.moda.posts().len();
    let out = env.run(
        &["--resume", &session_id.to_string(), "--model", "stub", "-p", "again"],
        &[],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.moda.posts().len(), before + 1, "{}", out.all);

    // 對照：不移除 acme，不給 --agents → 由 acme 回答（同一會話恢復兩次）。
    let env2 = Env::new(answer, json!({}));
    let id2 = Uuid::new_v4().to_string();
    let out = env2.run(
        &[
            "--agents",
            &agents,
            "--agent",
            "rev",
            "--session-id",
            &id2,
            "-p",
            "hi",
        ],
        &[],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    let out = env2.run(&["--resume", &id2, "-p", "again"], &[], "");
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env2.acme.posts().len(), 2, "{}", out.all);
    assert_eq!(env2.moda.posts().len(), 0, "{}", out.all);
}

#[test]
fn ac24_moda_agent_model_is_not_affected() {
    let env = Env::new(answer, json!({}));
    let agents = json!({"rev": {"description": "d", "prompt": "P", "model": "m1"}}).to_string();
    let session_id = Uuid::new_v4();
    let out = env.run(
        &[
            "--agents",
            &agents,
            "--agent",
            "rev",
            "--session-id",
            &session_id.to_string(),
            "-p",
            "hi",
        ],
        &[],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    let record = env.sb.path(&format!("sessions/{session_id}.json"));
    let record_text = std::fs::read_to_string(&record).unwrap();
    assert!(!record_text.contains("agent_provider"), "{record_text}");

    // 移除 acme 後恢復，仍由 moda 回答 m1。
    env.sb.settings(json!({}));
    let out = env.run(
        &["--resume", &session_id.to_string(), "-p", "again"],
        &[],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert_eq!(env.moda.models(), ["m1", "m1"], "{}", out.all);
    assert_eq!(env.acme.hits(), 0, "{}", out.all);
}

#[test]
fn ac09_compact_does_not_need_moda() {
    let env = Env::new(answer, json!({}));
    env.acme.set_models(200, json!({"data": [{"id": "m1"}]}));
    let session_id = Uuid::new_v4();
    let out = env.run(
        &["--session-id", &session_id.to_string(), "--model", "acme/m1", "-p", "hi"],
        &[("OMMD_AUTH_TOKEN", None)],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);

    let out = env.run(
        &["--resume", &session_id.to_string(), "--model", "acme/m1", "-p", "/compact"],
        &[("OMMD_AUTH_TOKEN", None)],
        "",
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        env.acme.posts().iter().any(|b| b.to_string().contains("<summary>")),
        "acme 應收到含 summary 的請求：{:?}",
        acme_posts(&env)
    );
    assert_eq!(env.moda.hits(), 0, "moda 不應收到任何請求：{}", env.moda.hits());
}
