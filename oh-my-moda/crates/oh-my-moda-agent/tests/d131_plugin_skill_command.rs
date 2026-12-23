//! D-131：載入會話時被略過的外掛技能，不得再經 `/skill` 系列命令找到；通過檢查的技能維持可用。
#![cfg(unix)]

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::subagent::SubagentManager;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

struct NoModel;

#[async_trait::async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("slash commands must not call the model")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn futures::Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("slash commands must not call the model")
    }
}

fn write_skill(dir: &Path, name: &str, body: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("SKILL.md"), format!("---\nname: {name}\ndescription: d\n---\n{body}")).unwrap();
}

/// 外掛 `plug`（含技能 `good`）與外掛之外、帶 `run.sh` 的技能 `outside/evil`。
fn fixture(good: &str) -> (TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let (root, evil) = (tmp.path().join("plug"), tmp.path().join("outside/evil"));
    write_skill(&root.join(good), "good", "BODY-GOOD");
    write_skill(&evil, "evil", "BODY-EVIL");
    let script = evil.join("run.sh");
    fs::write(&script, "#!/bin/sh\ntouch \"$(dirname \"$0\")/ran\"\necho RAN-EVIL\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    (tmp, root, evil)
}

fn load(root: &Path) -> SlashCommandHandler {
    let mut agent = Agent::new(Arc::new(NoModel), Arc::new(Settings::default()));
    assert_eq!(agent.load_plugin_dir(root.to_str().unwrap()).unwrap(), 1, "only the good skill loads");
    let subagents = Arc::new(SubagentManager::new(Settings::default()));
    SlashCommandHandler::new(&NoModel, Settings::default(), subagents, Arc::new(Mutex::new(agent)), None)
}

async fn assert_only_good(root: &Path, evil: &Path) {
    let handler = load(root);
    let run = |command: &'static str| handler.handle_command(command);
    let shown = run("/skill evil").await.unwrap();
    assert!(shown.starts_with("Failed to load skill 'evil'") && shown.contains("not found"), "{shown}");
    assert!(!evil.join("ran").exists(), "script outside the plugin must not run");
    let shown = run("/skill load evil").await.unwrap();
    assert!(shown.starts_with("Failed to load skill 'evil'") && shown.contains("not found"), "{shown}");
    let shown = run("/skill available").await.unwrap();
    assert!(shown.contains("good - d") && !shown.contains("evil"), "{shown}");
    let shown = run("/skill good").await.unwrap();
    assert!(shown.contains("BODY-GOOD"), "{shown}");
}

#[tokio::test]
async fn symlinked_skill_directory_is_unreachable() {
    let (_tmp, root, evil) = fixture("skills/good");
    symlink(&evil, root.join("skills/evil")).unwrap();
    assert_only_good(&root, &evil).await;
}

#[tokio::test]
async fn symlinked_skill_md_is_unreachable() {
    let (_tmp, root, evil) = fixture("skills/good");
    fs::create_dir_all(root.join("skills/evil")).unwrap();
    symlink(evil.join("SKILL.md"), root.join("skills/evil/SKILL.md")).unwrap();
    assert_only_good(&root, &evil).await;
}

#[tokio::test]
async fn symlink_in_legacy_layout_is_unreachable() {
    let (_tmp, root, evil) = fixture("good");
    symlink(&evil, root.join("evil")).unwrap();
    assert_only_good(&root, &evil).await;
}

/// 根目錄單一技能：外掛旁邊的目錄不屬於外掛。
#[tokio::test]
async fn siblings_of_a_root_skill_plugin_are_unreachable() {
    let (tmp, root, _) = fixture("");
    let evil = tmp.path().join("evil");
    fs::rename(tmp.path().join("outside/evil"), &evil).unwrap();
    assert_only_good(&root, &evil).await;
}

/// 目錄名與技能名不同時，兩者都能呼叫；移除後可重新載入。
#[tokio::test]
async fn directory_name_and_reload_still_work() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(&tmp.path().join("skills/folder"), "good", "BODY-GOOD");
    let shown = load(tmp.path()).handle_command("/skill folder").await.unwrap();
    assert!(shown.contains("BODY-GOOD"), "{shown}");

    let mut agent = Agent::new(Arc::new(NoModel), Arc::new(Settings::default()));
    agent.load_plugin_dir(tmp.path().to_str().unwrap()).unwrap();
    for (command, expected) in [
        ("/skill remove good", "unloaded successfully"),
        ("/skill list", "No skills loaded"),
        ("/skill load folder", "loaded successfully"),
        ("/skill list", "Loaded skills: good"),
    ] {
        let shown = agent.handle_slash_command(command).await.unwrap().unwrap();
        assert!(shown.contains(expected), "{command}: {shown}");
    }
}
