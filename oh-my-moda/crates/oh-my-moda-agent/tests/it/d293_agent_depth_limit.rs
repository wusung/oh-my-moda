//! D-293／D-331：`Agent` 工具巢狀深度上限。
//!
//! stub 模型對每一層子代理都回 `Agent` 呼叫（連續遞迴）。修正前每層都會
//! 巢狀 await 下一層、耗盡執行緒堆疊、行程以 signal 6 中止；修正後
//! 到達上限（預設 3，可由 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 調整）時
//! 子代理的 `Agent` 工具被移除，模型硬呼叫 `Agent` 會收到未知工具錯誤，
//! 行程正常結束；實際執行的子代理層數等於上限。

use async_trait::async_trait;
use futures::stream::{self, Stream};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_config::settings::{PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

const RECURSE_MARK: &str = "D293_RECURSE";
const MAIN_MARK: &str = "D293_RECURSE_MAIN";
/// 模型呼叫總數上限：修正前用來確保遞迴會到達堆疊溢位而非無限迴圈；
/// 修正後在深度上限處已停止，不會觸及此值。
const CALL_CAP: usize = 50;
struct RecurseModel {
    calls: AtomicUsize,
    main_calls: Mutex<usize>,
    saw_depth_error: Mutex<bool>,
}

/// 從 prompt 取第一個 `level=N`；主 agent（無標記）為 0。
fn level_of(prompt: &str) -> usize {
    prompt
        .find("level=")
        .and_then(|i| {
            let digits: String = prompt[i + 6..].chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse().ok()
        })
        .unwrap_or(0)
}

fn agent_call(id: &str, level: usize) -> Generation {
    Generation {
        thinking: Vec::new(),
        usage: None,
        text: String::new(),
        tool_calls: vec![ToolCall {
            id: id.into(),
            name: "Agent".into(),
            args: json!({"description": "recurse", "prompt": format!("{RECURSE_MARK} level={}", level + 1)}),
        }],
    }
}

fn text(t: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: t.into(), tool_calls: Vec::new() }
}

#[async_trait]
impl Model for RecurseModel {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        if !prompt.contains(RECURSE_MARK) {
            return Ok(text("ok"));
        }
        // 主 agent：第一次呼叫 Agent，收到結果後結束。
        if prompt.contains(MAIN_MARK) {
            let mut n = self.main_calls.lock().unwrap();
            *n += 1;
            return Ok(if *n == 1 { agent_call("toolu_main", 0) } else { text("MAIN_DONE") });
        }
        // 子代理收到深度錯誤後停止遞迴（模型的正常收尾）。
        if prompt.contains("巢狀深度") {
            *self.saw_depth_error.lock().unwrap() = true;
            return Ok(text("STOP"));
        }
        let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if n > CALL_CAP {
            return Ok(text("DONE"));
        }
        Ok(agent_call(&format!("toolu_rec{n}"), level_of(prompt)))
    }

    async fn stream(
        &self,
        prompt: &str,
        tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        let g = self.generate(prompt, tools).await?;
        Ok(Box::pin(stream::once(async move {
            Ok(GenerationChunk { thinking: None, text: Some(g.text), tool_calls: Some(g.tool_calls) })
        })))
    }
}

/// 與 subagent_tool_exec_test 相同的沙盒 cwd／HOME。
fn sandbox() -> &'static (PathBuf, Mutex<()>) {
    static SB: OnceLock<(PathBuf, Mutex<()>)> = OnceLock::new();
    SB.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap().keep();
        std::fs::create_dir_all(dir.join("home")).unwrap();
        unsafe {
            std::env::set_var("HOME", dir.join("home"));
            std::env::set_var("OMMD_MEMORY_DIR", dir.join("memory"));
        }
        std::env::set_current_dir(&dir).unwrap();
        (dir, Mutex::new(()))
    })
}

#[tokio::test]
async fn recursive_agent_calls_stop_at_depth_limit() {
    crate::isolated::isolated!();
    let (_dir, lock) = sandbox();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Auto;

    let model = Arc::new(RecurseModel {
        calls: AtomicUsize::new(0),
        main_calls: Mutex::new(0),
        saw_depth_error: Mutex::new(false),
    });
    let agent = Agent::new(model.clone(), Arc::new(settings));
    let out = agent
        .run(format!("{RECURSE_MARK}_MAIN go"), None)
        .await
        .expect("main run 應正常結束，不得因遞迴溢位而中止");

    // D-331：到達上限後子代理的 `Agent` 工具被移除，模型硬呼叫 `Agent` 回
    // 未知工具錯誤；實際執行的子代理層數等於上限（預設 3），主回合正常結束。
    assert_eq!(model.calls.load(Ordering::SeqCst), 3, "應執行 3 層子代理；stderr={}", out);
    assert!(!out.is_empty(), "主回合應有輸出");
}

#[tokio::test]
async fn twelve_layers_complete_when_limit_is_twelve() {
    crate::isolated::isolated!();
    let (_dir, lock) = sandbox();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    std::env::set_var("CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH", "12");
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Auto;

    let model = Arc::new(RecurseModel {
        calls: AtomicUsize::new(0),
        main_calls: Mutex::new(0),
        saw_depth_error: Mutex::new(false),
    });
    let agent = Agent::new(model.clone(), Arc::new(settings));
    let out = agent
        .run(format!("{RECURSE_MARK}_MAIN go"), None)
        .await
        .expect("main run 應正常結束，不得因遞迴溢位而中止");

    // 上限設為 12，12 層子代理皆應執行且行程正常結束（證明堆疊足夠）。
    assert_eq!(model.calls.load(Ordering::SeqCst), 12, "12 層皆應執行；out={out}");
    assert!(!out.is_empty(), "主回合應有輸出");
}
