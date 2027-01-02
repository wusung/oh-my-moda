//! D-373：`/skill available` 列出使用者（`~/.claude/skills`）與專案（`.claude/skills`）
//! 技能，而不把這兩個目錄加進 `search_paths()`（否則 `/skill <名稱>` 會執行它們的腳本）。
//!
//! `isolated!()`：會改變 `HOME` 與目前目錄，須獨立子行程。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use oh_my_moda_config::settings::{Settings, SkillOverride};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use async_trait::async_trait;
use futures::Stream;
use std::pin::Pin;

struct MockModel;

#[async_trait::async_trait]
impl Model for MockModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<Generation, anyhow::Error> {
        Ok(Generation {
            thinking: Vec::new(),
            usage: None,
            text: "ok".to_string(),
            tool_calls: Vec::new(),
        })
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error>
    {
        Ok(Box::pin(futures::stream::empty()))
    }
}

fn write_skill(
    root: &std::path::Path,
    name: &str,
    description: &str,
    script: Option<&str>,
) -> PathBuf {
    let dir = root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: {description}\n---\nbody of {name}\n"),
    )
    .unwrap();
    if let Some(s) = script {
        let p = dir.join("run.sh");
        std::fs::write(&p, s).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    dir
}

/// HOME 指向 `home`，目前目錄指向 `cwd`（須不在任何 git  repo 內，否則
/// `project_dirs` 會沿著 ancestry 往上掃到真正的 repo）。
fn env_for(home: &std::path::Path, cwd: &std::path::Path) {
    unsafe { std::env::set_var("HOME", home) };
    std::env::set_current_dir(cwd).unwrap();
}

fn make_agent() -> Agent {
    let mut settings = Settings::default();
    settings.skills.auto_load = false;
    settings.skills.paths = Vec::new();
    Agent::new(Arc::new(MockModel), Arc::new(settings))
}

async fn available(agent: &mut Agent) -> String {
    agent
        .handle_slash_command("/skill available")
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn user_skill_is_listed_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&home.path().join(".claude/skills"), "u", "user skill u", None);

    let mut agent = make_agent();
    let out = available(&mut agent).await;
    assert!(out.contains("u - user skill u"), "user skill should be listed: {out}");
    assert!(out.contains("[prompt] (") && out.contains(".claude/skills"), "{out}");
}

#[tokio::test]
async fn project_skill_is_listed_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&proj.path().join(".claude/skills"), "p", "project skill p", None);

    let mut agent = make_agent();
    let out = available(&mut agent).await;
    assert!(out.contains("p - project skill p"), "project skill should be listed: {out}");
}

#[tokio::test]
async fn same_name_listed_once_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&home.path().join(".claude/skills"), "shared", "user copy", None);
    write_skill(&proj.path().join(".claude/skills"), "shared", "project copy", None);

    let mut agent = make_agent();
    let out = available(&mut agent).await;
    let count = out.split("shared -").count() - 1;
    assert_eq!(count, 1, "same name should appear once: {out}");
}

#[tokio::test]
async fn two_names_listed_twice_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&home.path().join(".claude/skills"), "u", "user u", None);
    write_skill(&proj.path().join(".claude/skills"), "p", "project p", None);

    let mut agent = make_agent();
    let out = available(&mut agent).await;
    assert!(out.contains("u - user u"), "{out}");
    assert!(out.contains("p - project p"), "{out}");
    let count = out.split(" - ").count();
    assert!(count >= 2, "two skills -> two lines: {out}");
}

#[tokio::test]
async fn renamed_project_skill_not_listed_under_old_name_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    let pdir = write_skill(&proj.path().join(".claude/skills"), "p", "project p", None);
    // 改名：目錄 p 改為 skillz，舊名 p 不應再出現
    let renamed = proj.path().join(".claude/skills/skillz");
    std::fs::rename(&pdir, &renamed).unwrap();

    let mut agent = make_agent();
    let out = available(&mut agent).await;
    assert!(!out.contains("\np -"), "old name should not be listed: {out}");
    assert!(out.contains("skillz - project p"), "renamed skill listed under new name: {out}");
}

#[tokio::test]
async fn discover_false_not_listed_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&home.path().join(".claude/skills"), "u", "user u", None);

    let mut agent = make_agent();
    agent.skill_manager.discover = false;
    let out = available(&mut agent).await;
    assert!(!out.contains("u -"), "discover=false should not list user skill: {out}");
}

#[tokio::test]
async fn bare_not_listed_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&home.path().join(".claude/skills"), "u", "user u", None);

    let mut agent = make_agent();
    agent.bare = true;
    let out = available(&mut agent).await;
    assert!(!out.contains("u -"), "bare mode should not list user skill: {out}");
}

#[tokio::test]
async fn skill_overrides_off_not_listed_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&home.path().join(".claude/skills"), "u", "user u", None);

    let mut agent = make_agent();
    let mut overrides = BTreeMap::new();
    overrides.insert("u".to_string(), SkillOverride::Off);
    Arc::get_mut(&mut agent.settings)
        .unwrap()
        .skill_overrides = overrides;
    let out = available(&mut agent).await;
    assert!(!out.contains("u -"), "skillOverrides=off should not list: {out}");
}

#[tokio::test]
async fn skill_in_configured_paths_listed_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let extra = tempfile::tempdir().unwrap();
    env_for(home.path(), extra.path());
    write_skill(extra.path(), "u", "configured path skill u", None);

    let mut agent = make_agent();
    Arc::get_mut(&mut agent.settings)
        .unwrap()
        .skills
        .paths = vec![extra.path().to_string_lossy().to_string()];
    let out = available(&mut agent).await;
    assert!(out.contains("u - configured path skill u"), "skills.paths skill should be listed: {out}");
}
