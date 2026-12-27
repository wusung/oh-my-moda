//! D-037：subagent（`Agent` 工具）回的 tool_use 必須照主 agent 路徑執行
//! （權限判定、denyInsteadOfPrompting、PreToolUse hook），tool_result 送回
//! subagent 模型直到最終回答。
//!
//! 腳本化 stub 模型只交給主 agent；subagent 必須沿用父 agent 的 model 才會
//! 打到同一個 stub（修正前 `AgentTool` 自建 `ModaModel`，打 `/chat/completions`
//! 拿不到 tool_use，subagent 以空 output 結束）。

use async_trait::async_trait;
use futures::stream::{self, Stream};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::moda::ModaModel;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};

const MAIN_MARK: &str = "MAIN_AGENT";
const SUB_MARK: &str = "SUBTASK_WRITE";

/// 依 prompt 標記分流：主 agent（含 MAIN_AGENT）先呼叫 Agent 工具；
/// subagent（只含 SUBTASK_WRITE）先呼叫 write，第二次回續行文字。
struct ScriptedModel {
    out_file: String,
    /// subagent 端收到的每次 prompt（依序）。
    sub_prompts: Arc<Mutex<Vec<String>>>,
    main_calls: Mutex<usize>,
}

fn call(id: &str, name: &str, args: Value) -> Generation {
    Generation {
        thinking: Vec::new(), usage: None,
        text: String::new(),
        tool_calls: vec![ToolCall { id: id.into(), name: name.into(), args }],
    }
}

fn text(t: &str) -> Generation {
    Generation { thinking: Vec::new(), usage: None, text: t.into(), tool_calls: Vec::new() }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        if prompt.contains(MAIN_MARK) {
            let mut n = self.main_calls.lock().unwrap();
            *n += 1;
            return Ok(if *n == 1 {
                call("toolu_ag1", "Agent", json!({"description": "sub write", "prompt": format!("{SUB_MARK} please write")}))
            } else {
                text("MAIN_AFTER_AGENT_CONTINUED")
            });
        }
        if prompt.contains(SUB_MARK) {
            let mut p = self.sub_prompts.lock().unwrap();
            p.push(prompt.to_string());
            return Ok(if p.len() == 1 {
                call("toolu_sub1", "write", json!({"path": self.out_file, "content": "s"}))
            } else {
                text("SUBAGENT_TURN_CONTINUED")
            });
        }
        Ok(text("ok"))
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

/// 整個測試 binary 共用一個沙盒 cwd／HOME（工作目錄圍欄要求寫入落在 cwd 內）；
/// 兩個情境以鎖序列化，避免共用行程狀態互相干擾。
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

/// 跑一次「主 agent → Agent 工具 → subagent write」，回傳（主輸出、subagent prompts）。
async fn run_case(out_file: &str, settings: Settings) -> (String, Vec<String>) {
    let sub_prompts = Arc::new(Mutex::new(Vec::new()));
    let model = Arc::new(ScriptedModel {
        out_file: out_file.to_string(),
        sub_prompts: sub_prompts.clone(),
        main_calls: Mutex::new(0),
    });
    let agent = Agent::new(model, Arc::new(settings));
    let out = agent.run(format!("{MAIN_MARK} go"), None).await.expect("main run");
    let prompts = sub_prompts.lock().unwrap().clone();
    (out, prompts)
}

#[tokio::test]
async fn subagent_write_executes_and_turn_continues() {
    crate::isolated::isolated!();
    let (dir, lock) = sandbox();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Auto;
    let (out, prompts) = run_case("sub_out_a.txt", settings).await;

    assert_eq!(std::fs::read_to_string(dir.join("sub_out_a.txt")).ok().as_deref(), Some("s"), "subagent write 未執行");
    assert_eq!(prompts.len(), 2, "subagent 應有第 2 次模型請求（收到 tool_result 後續行），實際 {}", prompts.len());
    assert!(prompts[1].contains("toolu_sub1") || prompts[1].contains("sub_out_a.txt"), "第 2 次請求應帶 write 的 tool_result：{}", prompts[1]);
    assert!(out.contains("MAIN_AFTER_AGENT_CONTINUED"), "主回合未續行：{out}");
}

#[tokio::test]
async fn subagent_write_denied_by_deny_instead_of_prompting_and_turn_continues() {
    crate::isolated::isolated!();
    // REQ-128 AC-128-02：subagent 發出的寫檔同樣被 denyInsteadOfPrompting 拒絕、回合繼續。
    let (dir, lock) = sandbox();
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::Manual;
    settings.permissions.prompts = PermissionPrompts::User;
    settings.permissions.deny_instead_of_prompting = true;
    settings.permissions.allow = vec!["Agent".to_string()];
    let (out, prompts) = run_case("sub_out_b.txt", settings).await;

    assert!(!dir.join("sub_out_b.txt").exists(), "denyInsteadOfPrompting=true 時 subagent write 不得執行");
    assert_eq!(prompts.len(), 2, "subagent 收到拒絕後應續行（第 2 次請求），實際 {}", prompts.len());
    assert!(prompts[1].contains("denyInsteadOfPrompting"), "subagent 第 2 次請求應帶 denyInsteadOfPrompting 拒絕 tool_result：{}", prompts[1]);
    assert!(out.contains("MAIN_AFTER_AGENT_CONTINUED"), "主回合未續行：{out}");
}

// ---------- D-084: --agents 自訂類型委派沿用工具的 subagent_manager ----------

/// 模型：主 agent 第一次回 Agent 工具呼叫；之後每次 generate 皆為 subagent
/// exec_agent.run，將其 prompt（含系統提示，即自訂 agent type 的 prompt）
/// 記錄下來，再回純文字。
struct D084Model {
    sub_prompts: Arc<Mutex<Vec<String>>>,
    calls: Mutex<usize>,
}

#[async_trait]
impl Model for D084Model {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let n = {
            let mut c = self.calls.lock().unwrap();
            *c += 1;
            *c
        };
        if n == 1 {
            // 主 agent：委派給自訂 agent type custom-reviewer。
            return Ok(call(
                "toolu_ag1",
                "Agent",
                json!({
                    "description": "review",
                    "prompt": "please review",
                    "subagent_type": "custom-reviewer"
                }),
            ));
        }
        // subagent exec_agent.run：prompt 含系統提示（自訂 agent type 的 prompt）。
        self.sub_prompts.lock().unwrap().push(prompt.to_string());
        Ok(text("sub done"))
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        Ok(Box::pin(stream::once(async move {
            Ok(GenerationChunk {
                thinking: None, text: None,
                tool_calls: None,
            })
        })))
    }
}

#[tokio::test]
async fn d084_custom_agent_type_gets_custom_system_prompt() {
    crate::isolated::isolated!();
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Auto;
    let model = Arc::new(D084Model {
        sub_prompts: Arc::new(Mutex::new(Vec::new())),
        calls: Mutex::new(0),
    });
    let agent = Agent::new(model.clone(), Arc::new(settings.clone()));
    agent
        .subagent_manager
        .load_agent_types_from_json(
            r#"{"name":"custom-reviewer","description":"d","prompt":"You are a custom reviewer. REVIEW_PROMPT_MARKER","tools":["read"]}"#,
            false,
        )
        .unwrap();

    let out = agent.run("go".to_string(), None).await.expect("main run");
    let sub_prompts = model.sub_prompts.lock().unwrap().clone();

    assert!(!sub_prompts.is_empty(), "subagent 應被執行（exec_agent.run）");
    assert!(
        sub_prompts
            .iter()
            .any(|p| p.contains("REVIEW_PROMPT_MARKER")),
        "subagent system prompt 應含自訂 prompt，實際：{sub_prompts:?}"
    );
    assert!(out.contains("sub done"), "主回合應續行：{out}");
}

#[test]
fn d084_set_default_agent_type_keeps_custom_type_without_fallback() {
    crate::isolated::isolated!();
    let mut agent = Agent::new(
        Arc::new(ModaModel::new("mock_endpoint".to_string(), None)),
        Arc::new(Settings::default()),
    );
    agent
        .subagent_manager
        .load_agent_types_from_json(
            r#"{"name":"custom-reviewer","description":"d","prompt":"p"}"#,
            false,
        )
        .unwrap();
    agent.set_default_agent_type(Some("custom-reviewer".to_string()));
    assert_eq!(agent.default_agent_type(), Some("custom-reviewer"));
}
