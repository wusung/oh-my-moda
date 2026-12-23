use crate::subagent::{SubagentManager, DEFAULT_SUBAGENT_TYPE};

#[test]
fn counts_agents_until_they_end() {
    let manager = SubagentManager::new(Default::default());
    assert_eq!(manager.active_count(), 0);
    let first = manager.create_subagent(DEFAULT_SUBAGENT_TYPE, None).unwrap();
    let second = manager.create_subagent(DEFAULT_SUBAGENT_TYPE, None).unwrap();
    let running = manager.running(second);
    assert_eq!(manager.active_count(), 2);
    drop(running);
    assert_eq!(manager.active_count(), 1);
    assert_eq!(manager.list_subagents().len(), 2, "登記的狀態不變");
    manager.terminate_subagent(&first).unwrap();
    assert_eq!(manager.active_count(), 0);
}

#[test]
fn counting_leaves_queued_messages_alone() {
    let manager = SubagentManager::new(Default::default());
    let id = manager.create_subagent(DEFAULT_SUBAGENT_TYPE, None).unwrap();
    manager.send_message(&id, "prompt").unwrap();
    assert_eq!(manager.active_count(), 1);
    assert_eq!(manager.drain_messages(&id), ["prompt"]);
}
