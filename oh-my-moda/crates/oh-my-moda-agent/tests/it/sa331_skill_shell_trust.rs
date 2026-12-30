//! SA-331（REQ-302 FR-302-10、AC-302-13）：互動模式在未受信任的資料夾不執行專案技能的內嵌命令。
//! 互動模式不信任資料夾就不會啟動，所以由程式庫直接驗證這一層。
#![cfg(unix)]

use crate::isolated::isolated;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::{SkillPrompt, SlashCommandHandler};
use oh_my_moda_agent::subagent::SubagentManager;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::trust::{self, TrustLevel};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("沒有請求")
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("沒有請求")
    }
}

/// `dir/.claude/skills/<name>`，內嵌命令建立檔案 `<name>`。
fn skill(dir: &Path, name: &str) {
    let dir = dir.join(".claude/skills").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let text = format!("---\ndescription: d\nallowed-tools: Bash(touch *)\n---\nD !`touch {name}` D");
    std::fs::write(dir.join("SKILL.md"), text).unwrap();
}

async fn run(handler: &SlashCommandHandler, input: &str) -> String {
    let Some(SkillPrompt::Shell(skill)) = handler.top_level_skill_prompt(input).await else { panic!("{input}") };
    handler.run_skill_shell(&skill).await.unwrap()
}

#[tokio::test]
async fn sa331_untrusted_folder_does_not_run_project_commands() {
    isolated!();
    let tmp = tempfile::tempdir().unwrap();
    let (home, proj) = (tmp.path().join("home"), tmp.path().join("proj"));
    skill(&home, "mine");
    skill(&proj, "theirs");
    // SAFETY: 測試在自己的子行程執行，此時沒有其他執行緒讀寫環境變數。
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("OMMD_TMPDIR", tmp.path());
    }
    std::env::set_current_dir(&proj).unwrap();
    let settings = Settings::default();
    let agent = Arc::new(Mutex::new(Agent::new(Arc::new(NoModel), Arc::new(settings.clone()))));
    let manager = Arc::new(SubagentManager::new(settings.clone()));
    let handler = SlashCommandHandler::new(&NoModel, settings, manager, agent, None);

    trust::start(TrustLevel::Untrusted);
    let text = run(&handler, "/theirs").await;
    assert!(text.ends_with("D [shell command not run: this folder is not trusted] D"), "{text}");
    assert!(!proj.join("theirs").exists());
    run(&handler, "/mine").await;
    assert!(proj.join("mine").exists(), "使用者層的技能不受影響");

    trust::start(TrustLevel::Exact);
    run(&handler, "/theirs").await;
    assert!(proj.join("theirs").exists(), "信任後執行");
}
