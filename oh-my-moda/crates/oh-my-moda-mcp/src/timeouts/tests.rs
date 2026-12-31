use super::McpTimeouts;
use std::time::Duration;

#[test]
fn list_requests_keep_ten_minutes() {
    for unset in [McpTimeouts::default(), McpTimeouts::from_lookup(|_| None)] {
        assert_eq!(unset.request, Duration::from_secs(600));
        assert_eq!(unset.tool_call, Duration::from_millis(100_000_000));
    }
    let set = McpTimeouts::from_lookup(|k| (k == "MCP_TOOL_TIMEOUT").then(|| "1234".to_string()));
    assert_eq!((set.request, set.tool_call), (Duration::from_millis(1234), Duration::from_millis(1234)));
}
