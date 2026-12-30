//! Integration tests for D-102: plugin skills visible to interactive slash commands.
//!
//! 互動斜線命令必須能找到經 `load_plugin_dir`（--plugin-dir / --plugin-url / registry）載入的外掛技能。
//! SlashCommandHandler::handle_command 須同步主會話的 skill_manager（loaded_skills + config.paths）
//! 到暫存 agent，否則 `/skill <外掛技能名稱>` 會找不到技能。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::{SkillPrompt, SlashCommandHandler};
use oh_my_moda_agent::subagent::SubagentManager;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use oh_my_moda_config::settings::Settings;
use std::path::PathBuf;
use std::sync::Arc;
use async_trait::async_trait;
use serde_json::Value;
use futures::Stream;
use std::pin::Pin;

struct MockModel;

#[async_trait::async_trait]
impl Model for MockModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Generation, anyhow::Error> {
        Ok(Generation {
            thinking: Vec::new(),
            usage: None,
            text: "Test response".to_string(),
            tool_calls: Vec::new(),
        })
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error>
    {
        Ok(Box::pin(futures::stream::empty()))
    }
}

fn write_skill(dir: &std::path::Path, name: &str, body: &str) -> PathBuf {
    let skill_dir = dir.join(name);
    std::fs::create_dir_all(&skill_dir).unwrap();
    std::fs::write(
        skill_dir.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: {name} plugin\n---\n{body}"),
    )
    .unwrap();
    skill_dir
}

fn make_agent_with_plugin(plugin_dir: &std::path::Path) -> Agent {
    let mut settings = Settings::default();
    settings.skills.auto_load = false;
    let mut agent = Agent::new(Arc::new(MockModel), Arc::new(settings));
    let count = agent
        .load_plugin_dir(plugin_dir.to_str().unwrap())
        .expect("plugin should load");
    assert_eq!(count, 1);
    agent
}

fn make_handler(agent: Agent) -> SlashCommandHandler {
    let subagent_manager = Arc::new(SubagentManager::new(Settings::default()));
    SlashCommandHandler::new(
        &MockModel,
        Settings::default(),
        subagent_manager,
        Arc::new(std::sync::Mutex::new(agent)),
        None,
    )
}

#[tokio::test]
async fn plugin_skill_visible_to_slash_command_d102() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "greet-plugin", "echo hello from plugin");
    let agent = make_agent_with_plugin(tmp.path());
    let handler = make_handler(agent);

    // 經 /skill 子指令呼叫外掛技能，應回技能輸出而非 "Unknown command"
    let out = handler
        .handle_command("/skill greet-plugin")
        .await
        .expect("slash command should not error");
    assert!(
        !out.contains("Unknown command"),
        "plugin skill should be visible via /skill, got: {out}"
    );
    assert!(
        out.contains("hello from plugin"),
        "plugin skill output should appear, got: {out}"
    );
}

#[tokio::test]
async fn unknown_command_still_unknown_d102() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "some-plugin", "echo body");
    let agent = make_agent_with_plugin(tmp.path());
    let handler = make_handler(agent);

    // 不存在的斜線命令仍應回 "Unknown command"
    let out = handler
        .handle_command("/does-not-exist")
        .await
        .expect("slash command should return output, not error");
    assert!(
        out.contains("Unknown command"),
        "unknown command should report Unknown command, got: {out}"
    );
}

/// 頂層 `/<名稱>` 與 `/skill <名稱>` 同一查找路徑：三種外掛來源都要觸發技能內文。
fn make_agent_from_source(plugin_dir: &std::path::Path, source: &str) -> Agent {
    let mut settings = Settings::default();
    settings.skills.auto_load = false;
    let mut agent = Agent::new(Arc::new(MockModel), Arc::new(settings));
    let count = agent
        .load_plugin_from(plugin_dir.to_str().unwrap(), source)
        .expect("plugin should load");
    assert_eq!(count, 1);
    agent
}

#[tokio::test]
async fn top_level_plugin_skill_plugin_dir_d102() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "greet-plugin", "echo hello from plugin");
    let handler = make_handler(make_agent_with_plugin(tmp.path()));

    let out = handler
        .handle_command("/greet-plugin")
        .await
        .expect("slash command should not error");
    assert!(!out.contains("Unknown command"), "top-level plugin skill should run, got: {out}");
    assert!(out.contains("hello from plugin"), "skill body should appear, got: {out}");
}

#[tokio::test]
async fn top_level_plugin_skill_plugin_url_d102() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "greet-plugin", "echo hello from url plugin");
    let agent = make_agent_from_source(tmp.path(), "http://127.0.0.1:1/plugin.zip");
    let handler = make_handler(agent);

    let out = handler
        .handle_command("/greet-plugin")
        .await
        .expect("slash command should not error");
    assert!(!out.contains("Unknown command"), "top-level plugin skill should run, got: {out}");
    assert!(out.contains("hello from url plugin"), "skill body should appear, got: {out}");
}

#[tokio::test]
async fn top_level_plugin_skill_registry_d102() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "greet-plugin", "echo hello from registry plugin");
    let agent = make_agent_from_source(tmp.path(), "registry-plugin");
    let handler = make_handler(agent);

    let out = handler
        .handle_command("/greet-plugin")
        .await
        .expect("slash command should not error");
    assert!(!out.contains("Unknown command"), "top-level plugin skill should run, got: {out}");
    assert!(out.contains("hello from registry plugin"), "skill body should appear, got: {out}");
}

/// 互動模式：頂層 `/<外掛技能>` 回傳技能內文（供送進模型），三種來源共用同一路徑。
#[tokio::test]
async fn top_level_skill_prompt_returns_body_d102() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "greet-plugin", "Reply QA-greet-plugin.");
    let handler = make_handler(make_agent_with_plugin(tmp.path()));

    let Some(SkillPrompt::Text(body)) = handler.top_level_skill_prompt("/greet-plugin").await else {
        panic!("plugin skill should resolve");
    };
    assert!(body.contains("Reply QA-greet-plugin."), "skill body should be returned, got: {body}");
    assert!(handler.top_level_skill_prompt("/greet-plugin extra args").await.is_some());
}

/// 互動模式：不存在的名稱、判定表內的命令都不回技能內文。
#[tokio::test]
async fn top_level_skill_prompt_ignores_unknown_and_builtin_d102() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "greet-plugin", "body");
    let handler = make_handler(make_agent_with_plugin(tmp.path()));

    assert!(handler.top_level_skill_prompt("/does-not-exist").await.is_none());
    assert!(handler.top_level_skill_prompt("/help").await.is_none());
    assert!(handler.top_level_skill_prompt("hello").await.is_none());
}
