//! Unit tests for `ommd doctor` (REQ-065).

use super::*;

#[test]
fn endpoint_socket_addr_parses_scheme_host_and_port() {
    assert_eq!(
        endpoint_socket_addr("http://127.0.0.1:4000"),
        Some("127.0.0.1:4000".parse().unwrap())
    );
    assert_eq!(
        endpoint_socket_addr("https://127.0.0.1:443/"),
        Some("127.0.0.1:443".parse().unwrap())
    );
    // No scheme: default to port 443.
    assert_eq!(
        endpoint_socket_addr("127.0.0.1:9000"),
        Some("127.0.0.1:9000".parse().unwrap())
    );
    // Malformed.
    assert!(endpoint_socket_addr("http://").is_none());
    assert!(endpoint_socket_addr("not:a:port").is_none());
}

#[test]
fn bool_yes_no_maps_booleans() {
    assert_eq!(bool_yes_no(true), "yes");
    assert_eq!(bool_yes_no(false), "no");
}

#[test]
fn non_essential_traffic_disabled_honors_env() {
    let key = "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC";
    let was_set = env::var(key).is_ok();
    unsafe {
        env::remove_var(key);
    }
    assert!(!non_essential_traffic_disabled());
    unsafe {
        env::set_var(key, "1");
    }
    assert!(non_essential_traffic_disabled());
    unsafe {
        env::set_var(key, "0");
    }
    assert!(!non_essential_traffic_disabled());
    if was_set {
        unsafe {
            env::set_var(key, "1");
        }
    } else {
        unsafe {
            env::remove_var(key);
        }
    }
}

#[test]
fn commit_hash_is_not_unknown_inside_git_repo() {
    assert_ne!(commit_hash(), "unknown");
}

#[test]
fn install_method_is_a_known_label() {
    let method = install_method();
    assert!(
        method == "cargo"
            || method == "deploy script (moda platform)"
            || method == "custom"
            || method == "unknown",
        "unexpected install method: {method}"
    );
}
