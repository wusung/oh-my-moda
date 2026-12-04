use oh_my_moda_agent::tool::{MemoryTool, Tool};
use serde_json::json;

#[tokio::test]
async fn writes_memory_file_and_index() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mem_dir = temp_dir.path().join("memory");
    let tool = MemoryTool::with_dir(mem_dir.clone());

    let conversation = "tool output: {\"summary\": \"Use ff-only merge for swe branches\"}";
    let result = tool.invoke(json!({ "conversation": conversation })).await.unwrap();

    assert_eq!(result["written"], json!(true));
    let path = result["path"].as_str().unwrap().to_string();
    let content = std::fs::read_to_string(&path).unwrap();

    assert!(content.contains("name: use-ff-only-merge-for-swe-branches"));
    assert!(content.contains("type: project"));
    assert!(content.contains("## Key Decisions"));
    assert!(content.contains("- Use ff-only merge for swe branches"));
    assert!(content.contains("**Why:**"));
    assert!(content.contains("**How to apply:**"));

    let index = std::fs::read_to_string(mem_dir.join("MEMORY.md")).unwrap();
    assert!(index.contains("](use-ff-only-merge-for-swe-branches.md)"));
}

#[tokio::test]
async fn re_invoking_updates_instead_of_duplicating() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mem_dir = temp_dir.path().join("memory");
    let tool = MemoryTool::with_dir(mem_dir.clone());

    let conversation = r#"{"summary": "Deploy via deploy-ommd.sh after merge"}"#;
    let first = tool.invoke(json!({ "conversation": conversation })).await.unwrap();
    let second = tool.invoke(json!({ "conversation": conversation })).await.unwrap();
    assert_eq!(first["name"], second["name"]);

    let index = std::fs::read_to_string(mem_dir.join("MEMORY.md")).unwrap();
    let needle = "](deploy-via-deploy-ommd-sh-after-merge.md)";
    assert_eq!(index.matches(needle).count(), 1, "index must not duplicate entries:\n{}", index);
    assert!(mem_dir.join("deploy-via-deploy-ommd-sh-after-merge.md").exists());
}

#[tokio::test]
async fn no_summary_means_no_write() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mem_dir = temp_dir.path().join("memory");
    let tool = MemoryTool::with_dir(mem_dir.clone());

    let result = tool
        .invoke(json!({ "conversation": "plain text with no decision markers" }))
        .await
        .unwrap();

    assert_eq!(result["written"], json!(false));
    assert!(!mem_dir.exists() || std::fs::read_dir(&mem_dir).unwrap().next().is_none());
}

#[tokio::test]
async fn empty_summaries_returns_none() {
    let temp_dir = tempfile::tempdir().unwrap();
    let mem_dir = temp_dir.path().join("memory");
    let tool = MemoryTool::with_dir(mem_dir.clone());

    // JSON with no "summary" field
    let conversation = r#"{"tool_calls": [{"name": "bash", "args": {"command": "ls"}}]}"#;
    let result = tool.invoke(json!({ "conversation": conversation })).await.unwrap();

    assert_eq!(result["written"], json!(false));
    assert_eq!(result["reason"], json!("no key decisions (summary fields) detected in conversation"));
    assert!(!mem_dir.exists() || std::fs::read_dir(&mem_dir).unwrap().next().is_none());
}
