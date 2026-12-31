//! `subagent::transcript::recorded`：子代理紀錄檔的位置與權限（REQ-310 FR-310-30）。
//! 第 10 點每一種 `parent` 的結果位置、目錄 0700、檔案 0600。

use super::*;
use crate::agent::Agent;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, Model};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use tempfile::TempDir;
use uuid::Uuid;

struct NoModel;

#[async_trait::async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<serde_json::Value>>) -> Result<Generation, anyhow::Error> {
        unimplemented!()
    }

    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<serde_json::Value>>,
    ) -> Result<Pin<Box<dyn futures::Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        unimplemented!()
    }
}

fn agent() -> Agent {
    Agent::new(Arc::new(NoModel), Arc::new(Settings::default()))
}

fn subagent_id() -> Uuid {
    Uuid::parse_str("5a347b34-7b34-4b34-8b34-000000000349").expect("uuid")
}

fn recorder(agent: Agent, parent: Option<&Path>) -> crate::history::HistoryRecorder {
    recorded(agent, parent, &subagent_id()).history_recorder.expect("紀錄器")
}

#[test]
fn parent_none_uses_memory() {
    assert_eq!(recorder(agent(), None).transcript_path(), None);
}

#[test]
fn parent_non_messages_jsonl_uses_memory() {
    let home = TempDir::new().unwrap();
    let file = home.path().join("agent-11111111-1111-1111-1111-111111111111.jsonl");
    fs::write(&file, "{}").unwrap();
    assert_eq!(recorder(agent(), Some(Path::new(&file))).transcript_path(), None);
}

#[test]
fn parent_messages_jsonl_goes_to_subagents() {
    let home = TempDir::new().unwrap();
    let parent = home.path().join("sess.messages.jsonl");
    fs::write(&parent, "{}").unwrap();
    let rec = recorder(agent(), Some(Path::new(&parent)));
    rec.record(crate::history::HistoryEntry::User { text: "hi".into() });
    let expected = home.path().join("sess").join("subagents").join(format!("agent-{}.jsonl", subagent_id()));
    assert_eq!(rec.transcript_path().as_deref(), Some(Path::new(&expected)));
    // `sess`（<id>）與 `subagents` 都是 0700、檔案 0600；`<暫存>/subagents` 不存在。
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&home.path().join("sess")), 0o700, "<id> 目錄應為 0700");
    assert_eq!(mode(&home.path().join("sess").join("subagents")), 0o700, "subagents 目錄應為 0700");
    assert_eq!(mode(&expected), 0o600, "紀錄檔應為 0600");
    assert!(!home.path().join("subagents").exists());
}

#[test]
fn parent_in_subagents_stays_in_same_dir() {
    let home = TempDir::new().unwrap();
    let sub = home.path().join("sess").join("subagents");
    fs::create_dir_all(&sub).unwrap();
    let parent = sub.join(format!("agent-11111111-1111-1111-1111-111111111111.jsonl"));
    fs::write(&parent, "{}").unwrap();
    let rec = recorder(agent(), Some(Path::new(&parent)));
    let expected = sub.join(format!("agent-{}.jsonl", subagent_id()));
    assert_eq!(rec.transcript_path().as_deref(), Some(Path::new(&expected)));
    // 巢狀子代理不建立第二層 subagents：同一個目錄內直接放第二個檔案
    assert!(!sub.join("subagents").exists());
}

#[test]
fn symlink_subagents_dir_uses_memory_and_writes_nothing() {
    let home = TempDir::new().unwrap();
    let parent = home.path().join("sess.messages.jsonl");
    fs::write(&parent, "{}").unwrap();
    let target = home.path().join("target");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(home.path().join("sess")).unwrap();
    std::os::unix::fs::symlink(&target, home.path().join("sess").join("subagents")).unwrap();
    assert_eq!(recorder(agent(), Some(&parent)).transcript_path(), None);
    assert_eq!(
        fs::read_dir(&target).unwrap().count(),
        0,
        "連結的 subagents 目標內不得有新檔案"
    );
}

#[test]
fn symlink_id_dir_uses_memory_and_writes_nothing() {
    let home = TempDir::new().unwrap();
    let parent = home.path().join("sess.messages.jsonl");
    fs::write(&parent, "{}").unwrap();
    let target = home.path().join("target");
    fs::create_dir_all(&target).unwrap();
    let link = home.path().join("sess");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let before = fs::read_dir(&target).unwrap().count();
    assert_eq!(recorder(agent(), Some(Path::new(&parent))).transcript_path(), None);
    assert_eq!(
        fs::read_dir(&target).unwrap().count(),
        before,
        "連結的 <id> 目標內不得有新檔案"
    );
}

/// `main_session` 與 `recorded` 互為相反方向。
#[test]
fn main_session_reverses_recorded_path() {
    let home = TempDir::new().unwrap();
    let parent = home.path().join("sess.messages.jsonl");
    fs::write(&parent, "{}").unwrap();
    let sub = recorder(agent(), Some(Path::new(&parent))).transcript_path().expect("子代理紀錄檔");
    assert_eq!(main_session(&sub).unwrap(), home.path().join("sess.messages.jsonl"));
}

/// 巢狀子代理的紀錄檔：主會話檔在 `subagents` 的上一層旁。
#[test]
fn main_session_nested_subagent() {
    let home = TempDir::new().unwrap();
    let sub = home.path().join("sess").join("subagents").join(format!("agent-{}.jsonl", subagent_id()));
    fs::create_dir_all(sub.parent().unwrap()).unwrap();
    fs::write(&sub, "{}").unwrap();
    assert_eq!(main_session(&sub).unwrap(), home.path().join("sess.messages.jsonl"));
}

/// 不是 `<id>/subagents/agent-<uuid>.jsonl` 結構時回 `None`。
#[test]
fn main_session_none_for_other_structure() {
    let home = TempDir::new().unwrap();
    let file = home.path().join("sess.messages.jsonl");
    fs::write(&file, "{}").unwrap();
    assert_eq!(main_session(Path::new(&file)), None);
    let weird = home.path().join("sess").join("subagents").join("not-a-uuid.jsonl");
    fs::create_dir_all(weird.parent().unwrap()).unwrap();
    fs::write(&weird, "{}").unwrap();
    assert_eq!(main_session(&weird), None);
    let bad_uuid = home.path()
        .join("sess")
        .join("subagents")
        .join("agent-not-a-uuid.jsonl");
    fs::create_dir_all(bad_uuid.parent().unwrap()).unwrap();
    fs::write(&bad_uuid, "{}").unwrap();
    assert_eq!(main_session(&bad_uuid), None);
}
