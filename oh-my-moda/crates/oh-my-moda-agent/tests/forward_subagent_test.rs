use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::subagent::ForwardTarget;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::moda::ModaModel;
use std::sync::Arc;
use std::path::PathBuf;
use std::fs;

#[test]
fn test_forward_subagent_to_stdout() {
    let settings = Settings::default();
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    let mut agent = Agent::new(model, Arc::new(settings));

    // Create a subagent
    let subagent_id = agent.subagent_manager.create_subagent("default", None).unwrap();

    // Set forwarding target to stdout
    agent.set_forward_target(&subagent_id, ForwardTarget::Stdout).unwrap();

    // Forward text
    agent.forward_text(&subagent_id, "Test message").unwrap();
    // Output should appear in stdout (test passes if no error)
}

#[test]
fn test_forward_subagent_to_file() {
    let settings = Settings::default();
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    let mut agent = Agent::new(model, Arc::new(settings));

    // Create a subagent
    let subagent_id = agent.subagent_manager.create_subagent("default", None).unwrap();

    // Set forwarding target to a temporary file
    let temp_file = PathBuf::from("/tmp/forward_test.log");
    agent.set_forward_target(&subagent_id, ForwardTarget::File(temp_file.clone())).unwrap();

    // Forward text
    agent.forward_text(&subagent_id, "Test message to file").unwrap();

    // Verify file content
    let content = fs::read_to_string(&temp_file).unwrap();
    assert!(content.contains("Test message to file"));

    // Clean up
    fs::remove_file(temp_file).unwrap();
}

#[test]
fn test_forward_subagent_to_another_subagent() {
    let settings = Settings::default();
    let model = Arc::new(ModaModel::new("mock_endpoint".to_string(), None));
    let mut agent = Agent::new(model, Arc::new(settings));

    // Create two subagents
    let subagent1_id = agent.subagent_manager.create_subagent("default", None).unwrap();
    let subagent2_id = agent.subagent_manager.create_subagent("default", None).unwrap();

    // Set forwarding target from subagent1 to subagent2
    agent.set_forward_target(&subagent1_id, ForwardTarget::Subagent(subagent2_id)).unwrap();

    // Forward text
    agent.forward_text(&subagent1_id, "Test message to subagent").unwrap();
    // Test passes if no error
}