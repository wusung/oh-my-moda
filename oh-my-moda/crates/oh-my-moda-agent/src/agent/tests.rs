use super::*;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, Model};
use std::pin::Pin;

/// Isolate HOME so a developer's real ~/.claude/CLAUDE.md never leaks into
/// these tests (REQ-008 injection happens at Agent::new time).
static HOME_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn isolated_home() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-agent-test-home-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn set_home(dir: &std::path::Path) {
    // SAFETY: tests hold HOME_LOCK; the value is identical across calls.
    unsafe { std::env::set_var("HOME", dir) };
}

struct CapturingModel {
    prompts: Arc<std::sync::Mutex<Vec<String>>>,
}

#[async_trait::async_trait]
impl Model for CapturingModel {
    async fn generate(
        &self,
        prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<Generation, anyhow::Error> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        Ok(Generation {
            usage: None,
            text: "OK".to_string(),
            tool_calls: Vec::new(),
        })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<
        Pin<Box<dyn futures::Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        unimplemented!()
    }
}

#[tokio::test]
async fn agent_run_sends_system_prompt_as_first_message() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_home(&isolated_home());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let settings = Arc::new(Settings::default());
    let mut agent = Agent::new(model, settings);
    agent.set_default_agent_type(Some("default".to_string()));
    agent.system_prompt_append = Some("You only reply in uppercase.".to_string());

    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok());

    let captured = prompts.lock().unwrap();
    assert_eq!(captured.len(), 1);
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let msgs = payload.as_array().expect("messages must be an array");
    assert_eq!(msgs[0]["role"], "system");
    let sys = msgs[0]["content"].as_str().unwrap();
    assert!(sys.contains("You are running as agent type"));
    assert!(sys.contains("You only reply in uppercase"));
    assert_eq!(msgs[1]["role"], "user");
    assert_eq!(msgs[1]["content"], "Hello");
}

#[tokio::test]
async fn agent_run_without_system_prompt_sends_no_system_message() {
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_home(&isolated_home());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let settings = Arc::new(Settings::default());
    let agent = Agent::new(model, settings);

    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok());

    let captured = prompts.lock().unwrap();
// Expect one captured prompt (which is a JSON array of two messages: system and user)
    assert_eq!(captured.len(), 1);
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let msgs = payload.as_array().expect("messages must be an array");
    // First message should be the system prompt with the REQ-237 core system prompt as its base.
    assert_eq!(msgs[0]["role"], "system");
    let sys_content = msgs[0]["content"].as_str().unwrap();
    assert!(sys_content.contains("ommd"));
    assert!(sys_content.contains("concise"));
    assert!(sys_content.contains("confirmation"));
    // Second message should be user input
    assert_eq!(msgs[1]["role"], "user");
    assert_eq!(msgs[1]["content"], "Hello");
    // Ensure no additional system messages beyond the first one
    let system_count = msgs.iter().filter(|m| m["role"] == "system").count();
    assert_eq!(system_count, 1);
}

#[tokio::test]
async fn system_prompt_has_base_prompt_with_append_after_it() {
    // AC-202-03：未給 --append-system-prompt 時 system 訊息非空且含 base prompt；
    // AC-202-03／04：給 append 時 base prompt 與 append 皆在系統訊息中，append 位於
    // base prompt 之後（疊加不覆寫，CLAUDE.md 位於兩者之間，見 system_prompt_parts 順序）。
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_home(&isolated_home());
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let model = Arc::new(CapturingModel { prompts: prompts.clone() });
    let settings = Arc::new(Settings::default());
    let mut agent = Agent::new(model, settings);
    agent.set_default_agent_type(Some("default".to_string()));
    agent.system_prompt_append = Some("APPEND_MARKER_XYZ".to_string());
    let result = agent.run("Hello".to_string(), None).await;
    assert!(result.is_ok(), "agent.run 必須成功：{result:?}");
    let captured = prompts.lock().unwrap();
    assert_eq!(captured.len(), 1, "應只捕獲一次模型請求");
    let payload: serde_json::Value =
        serde_json::from_str(&captured[0]).expect("prompt must be valid JSON");
    let msgs = payload.as_array().expect("messages must be an array");
    assert_eq!(msgs[0]["role"], "system");
    let sys = msgs[0]["content"].as_str().unwrap();
    assert!(!sys.is_empty(), "base prompt 不得為空");
    assert!(sys.contains("You are ommd"), "系統訊息必須含 base prompt");
    let base_idx = sys.find("You are ommd").expect("base prompt 缺失");
    let append_idx = sys.find("APPEND_MARKER_XYZ").expect("append 缺失");
    assert!(base_idx < append_idx, "append 必須疊加在 base prompt 之後");
}
