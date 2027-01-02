//! D-373：`/skill available` 列出使用者（`~/.claude/skills`）與專案（`.claude/skills`）
//! 技能，而不把這兩個目錄加進 `search_paths()`（否則 `/skill <名稱>` 會執行它們的腳本）。
//!
//! 核心邏輯在 `SkillManager::available_skills`，測試直接呼叫並傳入明確的
//! `home`/`cwd`，避免 `dirs::home_dir()` 與環境變數 `HOME` 的不確定性；僅
//! end-to-end 測試 `/skill available` 斜線命令時才改變 `HOME`／目前目錄（需
//! `isolated!()`）。
//!
//! `Settings` 必須在 `Agent::new` 之前就組好：`Settings` 的 `Arc` 會被工具
//! 持有（refcount > 1），事後用 `Arc::get_mut` 會失敗。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use oh_my_moda_config::settings::{Settings, SkillOverride};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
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

fn write_skill(root: &Path, name: &str, description: &str) -> PathBuf {
    let dir = root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: {description}\n---\nbody of {name}\n"),
    )
    .unwrap();
    dir
}

fn base_settings() -> Settings {
    let mut settings = Settings::default();
    settings.skills.auto_load = false;
    settings.skills.paths = Vec::new();
    settings
}

fn make_agent() -> Agent {
    Agent::new(Arc::new(MockModel), Arc::new(base_settings()))
}

/// 直接呼叫 `SkillManager::available_skills`，傳入明確的 home/cwd/overrides。
fn list_available(
    agent: &Agent,
    home: Option<&Path>,
    cwd: &Path,
) -> Vec<oh_my_moda_agent::skills::SkillDefinition> {
    let (installed, _warnings) = agent
        .skill_manager
        .available_skills(home, cwd, &agent.settings.skill_overrides);
    installed
}

/// End-to-end：`HOME` 指向 `home`、目前目錄指向 `cwd`，再呼叫 `/skill available`。
/// 需 `isolated!()` 因為會改變 `HOME` 與目前目錄。
fn env_for(home: &Path, cwd: &Path) {
    unsafe { std::env::set_var("HOME", home) };
    std::env::set_current_dir(cwd).unwrap();
}

async fn slash_available(agent: &mut Agent) -> String {
    agent
        .handle_slash_command("/skill available")
        .await
        .unwrap()
        .unwrap()
}

fn names(skills: &[oh_my_moda_agent::skills::SkillDefinition]) -> Vec<String> {
    skills.iter().map(|s| s.name.clone()).collect()
}

#[tokio::test]
async fn user_skill_is_listed_d373() {
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    write_skill(&home.path().join(".claude/skills"), "u", "user skill u");
    let agent = make_agent();
    let got = names(&list_available(&agent, Some(home.path()), proj.path()));
    assert!(got.contains(&"u".to_string()), "user skill should be listed: {got:?}");
}

#[tokio::test]
async fn project_skill_is_listed_d373() {
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    write_skill(&proj.path().join(".claude/skills"), "p", "project skill p");
    let agent = make_agent();
    let got = names(&list_available(&agent, Some(home.path()), proj.path()));
    assert!(got.contains(&"p".to_string()), "project skill should be listed: {got:?}");
}

#[tokio::test]
async fn same_name_listed_once_d373() {
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    write_skill(&home.path().join(".claude/skills"), "shared", "user copy");
    write_skill(&proj.path().join(".claude/skills"), "shared", "project copy");
    let agent = make_agent();
    let got = names(&list_available(&agent, Some(home.path()), proj.path()));
    let count = got.iter().filter(|n| n.as_str() == "shared").count();
    assert_eq!(count, 1, "same name should appear once: {got:?}");
}

#[tokio::test]
async fn two_names_listed_twice_d373() {
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    write_skill(&home.path().join(".claude/skills"), "u", "user u");
    write_skill(&proj.path().join(".claude/skills"), "p", "project p");
    let agent = make_agent();
    let got = names(&list_available(&agent, Some(home.path()), proj.path()));
    assert!(got.contains(&"u".to_string()), "{got:?}");
    assert!(got.contains(&"p".to_string()), "{got:?}");
}

/// 技能名稱以 frontmatter `name` 為準，不隨目錄改名而變（`SkillCatalog`
/// 用目錄名作為預設，但 frontmatter `name` 會覆蓋）。同一個技能不會因
/// 目錄改名而同時以舊名與新名列出。
#[tokio::test]
async fn skill_name_comes_from_frontmatter_d373() {
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    // 目錄名為 `p`，但 frontmatter 宣告名稱為 `renamed-skill`。
    let dir = proj.path().join(".claude/skills/p");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("SKILL.md"),
        "---\nname: renamed-skill\ndescription: renamed skill\n---\nbody\n",
    )
    .unwrap();
    let agent = make_agent();
    let got = names(&list_available(&agent, Some(home.path()), proj.path()));
    assert!(
        got.contains(&"renamed-skill".to_string()),
        "frontmatter name should be used: {got:?}"
    );
    assert!(
        !got.contains(&"p".to_string()),
        "directory name should not leak into listing: {got:?}"
    );
}

#[tokio::test]
async fn discover_false_not_listed_d373() {
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    write_skill(&home.path().join(".claude/skills"), "u", "user u");
    let mut settings = base_settings();
    let mut agent = Agent::new(Arc::new(MockModel), Arc::new(settings));
    agent.skill_manager.discover = false;
    let got = names(&list_available(&agent, Some(home.path()), proj.path()));
    assert!(got.is_empty(), "discover=false should list nothing: {got:?}");
}

#[tokio::test]
async fn skill_overrides_off_not_listed_d373() {
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    write_skill(&home.path().join(".claude/skills"), "u", "user u");
    let mut settings = base_settings();
    let mut overrides = BTreeMap::new();
    overrides.insert("u".to_string(), SkillOverride::Off);
    settings.skill_overrides = overrides;
    let agent = Agent::new(Arc::new(MockModel), Arc::new(settings));
    let got = names(&list_available(&agent, Some(home.path()), proj.path()));
    assert!(!got.contains(&"u".to_string()), "skillOverrides=off should not list: {got:?}");
}

#[tokio::test]
async fn skill_in_configured_paths_listed_d373() {
    let extra = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    write_skill(extra.path(), "u", "configured path skill u");
    let mut settings = base_settings();
    settings.skills.paths = vec![extra.path().to_string_lossy().to_string()];
    let agent = Agent::new(Arc::new(MockModel), Arc::new(settings));
    let got = names(&list_available(&agent, None, proj.path()));
    assert!(
        got.contains(&"u".to_string()),
        "skills.paths skill should be listed: {got:?}"
    );
}

/// End-to-end：`/skill available` 斜線命令列出使用者技能（D-373 核心行為）。
#[tokio::test]
async fn user_skill_listed_via_slash_command_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&home.path().join(".claude/skills"), "u", "user skill u");
    let mut agent = make_agent();
    let out = slash_available(&mut agent).await;
    assert!(
        out.contains("u - user skill u"),
        "user skill should appear in /skill available: {out}"
    );
}

/// bare 模式不列使用者／專案技能（D-373）。
#[tokio::test]
async fn bare_not_listed_via_slash_command_d373() {
    crate::isolated::isolated!();
    let home = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    env_for(home.path(), proj.path());
    write_skill(&home.path().join(".claude/skills"), "u", "user skill u");
    let mut agent = make_agent();
    agent.bare = true;
    let out = slash_available(&mut agent).await;
    assert!(
        !out.contains("u -"),
        "bare mode should not list user skill: {out}"
    );
}
