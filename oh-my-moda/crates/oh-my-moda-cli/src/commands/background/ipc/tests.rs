use super::*;

#[test]
fn ipc_msg_serialization_roundtrip() {
    let msgs: Vec<IpcMsg> = vec![
        IpcMsg::Prompt { text: "hello".to_string() },
        IpcMsg::Approve { tool_use_id: "call_1".to_string() },
        IpcMsg::Deny { tool_use_id: "call_2".to_string() },
        IpcMsg::StatusQuery,
        IpcMsg::Output { text: "hi".to_string() },
        IpcMsg::Status { status: "waiting".to_string(), waiting_for: Some("permission prompt".to_string()) },
        IpcMsg::ApprovalRequest { tool: "Bash".to_string(), shown: "Bash(rm -rf /)".to_string(), tool_use_id: "call_3".to_string() },
        IpcMsg::End { ok: true },
    ];
    for m in msgs {
        let json = serde_json::to_string(&m).unwrap();
        let back: IpcMsg = serde_json::from_str(&json).unwrap();
        assert_eq!(format!("{m:?}"), format!("{back:?}"));
    }
}

#[test]
fn ipc_socket_path_is_under_store_dir() {
    let dir = tempfile::TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    let (cmd_tx, _cmd_rx) = mpsc::unbounded_channel::<IpcMsg>();
    let (_evt_tx, evt_rx) = broadcast::channel::<IpcMsg>(16);
    let server = IpcServer::bind(&store, "abc12345", cmd_tx, evt_rx).expect("bind");
    assert!(server.path().starts_with(dir.path()));
    assert!(server.path().file_name().and_then(|n| n.to_str()).map_or(false, |n| n.ends_with(IPC_SUFFIX)));
}
