//! SA-323：子代理的 Bash 同樣受 `Read(路徑)` 的 deny 限制。
#![cfg(unix)]

#[allow(dead_code)]
mod d182_support;
use d182_support::*;
use serde_json::json;

#[test]
fn subagent_bash_obeys_read_deny() {
    for (deny, blocked) in [(json!([]), false), (json!(["Read(secret.txt)"]), true)] {
        let env = Env::new();
        env.put("secret.txt", "TOPSECRET-VALUE");
        let delegate = call("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "general-purpose"}));
        let cat = call("bash", json!({"command": "cat secret.txt"}));
        let settings = json!({"permissions": {"defaultMode": "bypassPermissions", "deny": deny}});
        let run = env.print(&[], settings, vec![vec![delegate], vec![cat]]);
        let sent = json!(run.requests).to_string();
        assert_eq!(!sent.contains("TOPSECRET-VALUE"), blocked, "{sent}");
        assert_eq!(sent.contains("permission denied"), blocked, "{sent}");
    }
}
