//! REQ-196 回歸測試：上限解析、wrap-up 計入上限、上限 1、no-progress 先 wrap-up、錯誤訊息契約。
use super::super::tests::{allow_bash_settings, counting_tool_setup, ENV_LOCK};
use super::*;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_model::traits::{GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::pin::Pin;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// 依序回應並記下每次收到的 prompt（最後一則訊息即可判定是否為 wrap-up 請求）。
struct ScriptModel {
    responses: Vec<Generation>,
    prompts: Mutex<Vec<String>>,
}

#[async_trait]
impl Model for ScriptModel {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        let mut prompts = self.prompts.lock().unwrap();
        let idx = prompts.len();
        prompts.push(prompt.to_string());
        Ok(self.responses.get(idx).cloned().unwrap_or(Generation {
            thinking: Vec::new(), usage: None,
            text: "WRAP-TEXT".to_string(),
            tool_calls: Vec::new(),
        }))
    }
    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        let g = self.generate(prompt, tools).await?;
        let chunk = GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) };
        Ok(Box::pin(futures::stream::once(async move { Ok(chunk) })))
    }
}

fn tool_turn(i: usize, command: &str) -> Generation {
    Generation {
        thinking: Vec::new(), usage: None,
        text: String::new(),
        tool_calls: vec![ToolCall { id: format!("call_{i}"), name: "bash".to_string(), args: json!({ "command": command }) }],
    }
}

fn distinct(n: usize) -> Vec<Generation> {
    (0..n).map(|i| tool_turn(i, &format!("echo {i}"))).collect()
}

fn text(t: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: t.to_string(), tool_calls: Vec::new() }
}

/// 以上限 `limit`（None＝無上限；經 TEST_LIMIT，來源視同 OMMD_MAX_ITERATIONS）跑一次 loop；
/// 回傳（結果、模型請求 prompts、工具執行次數）。
async fn run_with(limit: Option<u32>, responses: Vec<Generation>) -> (Result<String, anyhow::Error>, Vec<String>, usize) {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    unsafe { std::env::remove_var("OMMD_NO_PROGRESS_LIMIT") };
    TEST_LIMIT.with(|c| c.set(Some(limit)));
    let (tools, calls) = counting_tool_setup();
    let model = Arc::new(ScriptModel { responses, prompts: Mutex::new(Vec::new()) });
    let mut loop_ = AgenticLoop::new(model.clone(), tools, allow_bash_settings());
    let result = loop_.run("go".to_string(), None).await;
    TEST_LIMIT.with(|c| c.set(None));
    let prompts = model.prompts.lock().unwrap().clone();
    (result, prompts, calls.load(Ordering::SeqCst))
}

#[test]
fn resolve_precedence_flag_env_mode_default() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
    unsafe { std::env::remove_var("OMD_MAX_ITERATIONS") };
    assert_eq!(resolve_with(0, true), (None, LimitSource::PrintDefault), "FR-196-01: -p unlimited");
    assert_eq!(resolve_with(0, false), (Some(1000), LimitSource::InteractiveDefault), "FR-196-02");
    unsafe { std::env::set_var("OMMD_MAX_ITERATIONS", "77") }; // 夠大，不影響並行 loop 測試
    assert_eq!(resolve_with(0, true), (Some(77), LimitSource::Env));
    assert_eq!(resolve_with(5, true), (Some(5), LimitSource::Flag), "AC-196-05: flag > env");
    unsafe { std::env::set_var("OMMD_MAX_ITERATIONS", "abc") };
    assert_eq!(resolve_with(0, true), (None, LimitSource::PrintDefault), "invalid env -> mode default");
    unsafe { std::env::remove_var("OMMD_MAX_ITERATIONS") };
}

#[test]
fn limit_reached_wrap_up_is_last_turn() {
    let mut g = LoopGuard::new(None);
    g.max_iterations = Some(3);
    assert!(!g.limit_reached(2) && g.limit_reached(3) && g.can_request_wrap_up(2));
    g.max_iterations = Some(1);
    assert!(!g.limit_reached(1) && g.limit_reached(2) && !g.can_request_wrap_up(1));
    g.max_iterations = None;
    assert!(!g.limit_reached(u32::MAX) && g.can_request_wrap_up(u32::MAX));
}

#[tokio::test]
async fn max_turns_3_sends_exactly_3_requests_including_wrap_up() {
    let (result, prompts, calls) = run_with(Some(3), distinct(99)).await;
    let msg = result.unwrap_err().to_string();
    assert_eq!(prompts.len(), 3, "Lead OQ-2(b): wrap-up counts toward the limit");
    assert_eq!(calls, 2);
    assert!(prompts[2].contains("最大迭代次數"), "last request is the wrap-up");
    // AC-196-02/11 + FR-196-06 contract.
    for needle in ["maximum iterations (3)", "--max-turns", "OMMD_MAX_ITERATIONS", "OMD_MAX_ITERATIONS", "Limit precedence", "Limit 3 set by OMMD_MAX_ITERATIONS", "Wrap-up:\n"] {
        assert!(msg.contains(needle), "missing {needle:?} in: {msg}");
    }
}

#[tokio::test]
async fn max_turns_1_runs_one_turn_then_local_wrap_up() {
    let (result, prompts, calls) = run_with(Some(1), distinct(99)).await;
    let msg = result.unwrap_err().to_string();
    assert_eq!((prompts.len(), calls), (1, 1));
    for needle in ["maximum iterations (1)", "已完成", "未完成", "建議下一步"] {
        assert!(msg.contains(needle), "missing {needle:?} in: {msg}");
    }
    let (result, prompts, _) = run_with(Some(1), vec![text("hi")]).await;
    assert_eq!((result.unwrap(), prompts.len()), ("hi".to_string(), 1), "text-only answer within the limit succeeds");
}

#[tokio::test]
async fn unlimited_print_default_and_empty_wrap_up_text() {
    // 無上限（-p 預設）：13 步任務照常完成。
    let mut responses = distinct(13);
    responses.push(text("FINAL-DONE-13"));
    let (result, _, calls) = run_with(None, responses).await;
    assert_eq!((result.unwrap(), calls), ("FINAL-DONE-13".to_string(), 13));
    // wrap-up 回合只回工具呼叫、無文字 → 本地摘要。
    let mut responses = distinct(1);
    responses.push(tool_turn(9, "echo wrap"));
    let msg = run_with(Some(2), responses).await.0.unwrap_err().to_string();
    assert!(msg.contains("Wrap-up:\n已完成：1 個工具呼叫"), "msg: {msg}");
}

/// SA-381 裁決 7：（既有上限，代理的 maxTurns）→ 取較小者；既有上限為 `None`（`-p` 預設）時用代理的值。
#[test]
fn agent_max_turns_takes_the_smaller_limit() {
    let agent = LimitSource::AgentDefinition;
    let existing = LimitSource::Env; // TEST_LIMIT 的來源視同環境變數
    let rows = [
        (Some(10), Some(2), Some(2), agent),
        (Some(10), Some(10), Some(10), existing),
        (Some(10), Some(50), Some(10), existing),
        (Some(10), None, Some(10), existing),
        (None, Some(2), Some(2), agent),
        (None, None, None, existing),
    ];
    for (limit, max_turns, expected, source) in rows {
        TEST_LIMIT.with(|c| c.set(Some(limit)));
        let guard = LoopGuard::new(max_turns);
        TEST_LIMIT.with(|c| c.set(None));
        assert_eq!((guard.max_iterations, guard.limit_source), (expected, source), "{limit:?} {max_turns:?}");
    }
}

#[tokio::test]
async fn no_progress_wraps_up_before_abort() {
    let same: Vec<Generation> = (0..5).map(|i| tool_turn(i, "echo same")).collect();
    let (result, prompts, calls) = run_with(None, same).await;
    let msg = result.unwrap_err().to_string();
    assert_eq!(calls, 2, "3rd identical call not executed (FR-196-08): {msg}");
    assert_eq!(prompts.len(), 4, "3 tool turns + 1 wrap-up (Lead OQ-2(c))");
    let last = &prompts[3];
    assert!(last.contains("偵測到沒有進展") && last.contains("not executed: agentic loop stopped"), "{last}");
    assert!(msg.contains("no progress detected") && msg.contains("Wrap-up:\n"), "msg: {msg}");
    assert!(!msg.contains("maximum iterations"), "subtype stays error_during_execution: {msg}");
}
