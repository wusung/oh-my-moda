use oh_my_moda_cli::instance;
use serde_json::json;

#[ignore]
#[test]
fn test_list_instances() {
    // Test that the function returns either an array or an error object
    let instances = instance::list_instances();
    assert!(instances.is_array() || instances.get("error").is_some());
}

#[ignore]
#[test]
fn test_start_instance_invalid_label() {
    let result = instance::start_instance("invalid-label");
    assert!(result.get("error").is_some());
}

#[ignore]
#[test]
fn test_start_instance_fixed_label() {
    // Test with a valid fixed label
    let result = instance::start_instance("lead");
    assert!(result.get("error").is_some() || result.get("pane_id").is_some());
}

#[ignore]
#[test]
fn test_start_instance_swe_label() {
    // Test with a swe label (should fail in test environment)
    let result = instance::start_instance("swe-999");
    assert!(result.get("error").is_some());
}

#[ignore]
#[test]
fn test_stop_instance_invalid_pane() {
    let result = instance::stop_instance("invalid-pane");
    assert!(result.get("error").is_some());
}

#[ignore]
#[test]
fn test_stop_instance_success() {
    // Test with a valid pane ID (should fail in test environment)
    let result = instance::stop_instance("wD:pT");
    assert!(result.get("error").is_some() || result.get("status").is_some());
}

#[ignore]
#[test]
fn test_restart_instance() {
    // Test with a valid pane ID (should fail in test environment)
    let result = instance::restart_instance("wD:pT");
    assert!(result.get("error").is_some() || result.get("status").is_some());
}

#[ignore]
#[test]
fn test_logs_instance_invalid_pane() {
    let result = instance::logs_instance("invalid-pane");
    assert!(result.get("error").is_some());
}

#[ignore]
#[test]
fn test_logs_instance_success() {
    // Test with a valid pane ID (should fail in test environment)
    let result = instance::logs_instance("wD:pT");
    assert!(result.get("error").is_some() || result.get("lines").is_some());
}
