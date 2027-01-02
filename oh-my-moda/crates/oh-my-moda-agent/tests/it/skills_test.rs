//! Integration tests for the /skill slash command (REQ-007).
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use oh_my_moda_config::settings::Settings;
use std::sync::Arc;
use async_trait::async_trait;
use serde_json::Value;
use futures::Stream;
use std::pin::Pin;

struct MockModel;

#[async_trait::async_trait]
impl Model for MockModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        Ok(Generation {
        thinking: Vec::new(), usage: None, text: "Test response".to_string(), tool_calls: Vec::new() })
    }
    async fn stream(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        Ok(Box::pin(futures::stream::empty()))
    }
}

fn test_agent(skills_dir: &std::path::Path) -> Agent {
    let mut settings = Settings::default();
    settings.skills.paths = vec![skills_dir.to_string_lossy().to_string()];
    settings.skills.auto_load = false;
    Agent::new(Arc::new(MockModel), Arc::new(settings))
}

fn write_skill(dir: &std::path::Path, name: &str, frontmatter: &str, body: &str, script: Option<&str>) {
    let skill_dir = dir.join(name);
    std::fs::create_dir_all(&skill_dir).unwrap();
    std::fs::write(skill_dir.join("SKILL.md"), format!("---\n{frontmatter}\n---\n{body}")).unwrap();
    if let Some(script_body) = script {
        let script_path = skill_dir.join("run.sh");
        std::fs::write(&script_path, script_body).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
}

#[tokio::test]
async fn skill_execute_with_args_ac_007_01_02() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(
        tmp.path(),
        "greet",
        "name: greet\ndescription: greets someone",
        "",
        Some("#!/bin/sh\necho \"hello $1 $2\"\n"),
    );
    let mut agent = test_agent(tmp.path());

    let out = agent.handle_slash_command("/skill greet world foo").await.unwrap().unwrap();
    assert!(!out.contains("hello world foo"), "腳本不得執行：{out}");
    assert!(out.contains("Base directory for this skill: ") && out.contains("world foo"), "{out}");
}

#[tokio::test]
async fn skill_shows_the_body_and_runs_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(
        tmp.path(),
        "boom",
        "name: boom\ndescription: has a script",
        "BOOM-BODY",
        Some("#!/bin/sh\necho oops-detail >&2\nexit 3\n"),
    );
    let mut agent = test_agent(tmp.path());

    let out = agent.handle_slash_command("/skill boom").await.unwrap().unwrap();
    assert!(out.ends_with("BOOM-BODY"), "{out}");
    assert!(!out.contains("oops-detail"), "腳本不得執行：{out}");
}

#[tokio::test]
async fn skill_available_lists_installed_skills_ac_007_04() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "alpha", "name: alpha\ndescription: first skill", "", None);
    write_skill(tmp.path(), "beta", "name: beta\ndescription: second skill", "", Some("#!/bin/sh\necho hi\n"));
    let mut agent = test_agent(tmp.path());

    let out = agent.handle_slash_command("/skill available").await.unwrap().unwrap();
    assert!(out.contains("alpha"), "missing alpha: {out}");
    assert!(out.contains("beta"), "missing beta: {out}");
    assert!(out.contains("first skill"));
}

#[tokio::test]
async fn unknown_skill_reports_error_without_crashing() {
    let tmp = tempfile::tempdir().unwrap();
    let mut agent = test_agent(tmp.path());
    let out = agent.handle_slash_command("/skill does-not-exist").await.unwrap().unwrap();
    assert!(out.contains("does-not-exist"), "output should name the missing skill: {out}");
}

#[tokio::test]
async fn prompt_only_skill_returns_skill_md_body() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "guide", "name: guide\ndescription: prompt only", "Do the thing carefully.", None);
    let mut agent = test_agent(tmp.path());
    let out = agent.handle_slash_command("/skill guide").await.unwrap().unwrap();
    assert!(out.contains("Do the thing carefully."), "unexpected output: {out}");
}

#[tokio::test]
async fn load_list_remove_roundtrip() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "echox", "name: echox\ndescription: test skill", "", None);
    let mut agent = test_agent(tmp.path());

    let out = agent.handle_slash_command("/skill list").await.unwrap().unwrap();
    assert_eq!(out, "No skills loaded");

    let out = agent.handle_slash_command("/skill load echox").await.unwrap().unwrap();
    assert!(out.contains("loaded successfully"), "{out}");

    let out = agent.handle_slash_command("/skill list").await.unwrap().unwrap();
    assert_eq!(out, "Loaded skills: echox");

    let out = agent.handle_slash_command("/skill remove echox").await.unwrap().unwrap();
    assert!(out.contains("unloaded"), "{out}");

    let out = agent.handle_slash_command("/skill list").await.unwrap().unwrap();
    assert_eq!(out, "No skills loaded");
}
