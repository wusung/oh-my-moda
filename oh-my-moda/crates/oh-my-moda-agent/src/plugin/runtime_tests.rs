//! 執行期外掛 hook：資料目錄 id 規則，以及子代理沿用外掛（SA-348 裁決 1、4）。
use super::*;
use crate::agent::Agent;
use async_trait::async_trait;
use futures::stream::Stream;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::{Value, json};
use std::pin::Pin;
use std::sync::Arc;

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        anyhow::bail!("not used")
    }

    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("not used")
    }
}

/// 外掛只有一個 Stop hook；manifest 的名稱可與登記名稱不同。
fn hook_plugin(manifest_name: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("hooks")).unwrap();
    std::fs::create_dir_all(dir.path().join(".claude-plugin")).unwrap();
    std::fs::write(
        dir.path().join("hooks/hooks.json"),
        json!({"hooks": {"Stop": [{"hooks": [{"command": "true"}]}]}}).to_string(),
    )
    .unwrap();
    std::fs::write(dir.path().join(".claude-plugin/plugin.json"), json!({"name": manifest_name}).to_string()).unwrap();
    dir
}

fn agent() -> Agent {
    Agent::new(Arc::new(NoModel), Arc::new(Settings::default()))
}

#[test]
fn data_id_follows_the_install_and_inline_rules() {
    assert_eq!(data_id("a.b", true), "a-b");
    assert_eq!(data_id("a-b", true), data_id("a.b", true));
    assert_eq!(data_id("", true), "plugin");
    assert_eq!(data_id("x y", false), "x-y-inline");
    assert_eq!(data_id("x", true), "x");
}

#[test]
fn installed_plugin_uses_the_registry_name_for_its_data_dir() {
    let dir = hook_plugin("manifest-name");
    let mut a = agent();
    a.load_installed_plugin(dir.path().to_str().unwrap(), "reg.name").unwrap();
    let hooks = a.plugin_hooks();
    assert_eq!(hooks.len(), 1);
    assert_eq!(hooks[0].data_dir, data_dir_for(&data_id("reg.name", true)));
    assert_ne!(hooks[0].data_dir, data_dir_for(&data_id("manifest-name", false)));
}

#[test]
fn inline_plugin_uses_the_manifest_name_with_inline_suffix() {
    let dir = hook_plugin("manifest-name");
    let mut a = agent();
    a.load_plugin_dir(dir.path().to_str().unwrap()).unwrap();
    assert_eq!(a.plugin_hooks()[0].data_dir, data_dir_for(&data_id("manifest-name", false)));
}

#[test]
fn subagent_inherits_plugin_hooks_without_a_skill_tool() {
    let dir = hook_plugin("p");
    let mut parent = agent();
    parent.load_installed_plugin(dir.path().to_str().unwrap(), "p").unwrap();
    let mut child = agent();
    child.inherit_skills(parent.loaded_plugins.clone(), false, None);
    assert_eq!(child.plugin_hooks().len(), 1, "外掛 hook 不依賴 Skill 工具");
    assert!(!child.tools.contains_key("Skill"));
}
