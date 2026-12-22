use super::*;

#[test]
fn default_port_appended_to_bare_host() {
    assert_eq!(normalize_remote_addr("localhost").unwrap(), "localhost:15001");
    assert_eq!(normalize_remote_addr(" 10.0.0.1 ").unwrap(), "10.0.0.1:15001");
}

#[test]
fn explicit_port_kept() {
    assert_eq!(normalize_remote_addr("localhost:2000").unwrap(), "localhost:2000");
}

#[test]
fn ipv6_forms() {
    assert_eq!(normalize_remote_addr("[::1]").unwrap(), "[::1]:15001");
    assert_eq!(normalize_remote_addr("[::1]:2000").unwrap(), "[::1]:2000");
    assert_eq!(normalize_remote_addr("::1").unwrap(), "[::1]:15001");
}

#[test]
fn invalid_inputs_rejected() {
    for bad in ["", "  ", ":15001", "host:", "host:0", "host:70000", "host:abc", "[::1", "[]:1", "[::1]x"] {
        assert!(normalize_remote_addr(bad).is_err(), "expected error for {bad:?}");
    }
}
