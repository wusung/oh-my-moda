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

/// D-223：子代理的規則對應與主會話相同。deny `Read` 時可覆寫、不可複製；deny `Edit` 時兩者都不行。
#[test]
fn subagent_bash_uses_the_same_rule_mapping() {
    for (deny, written, copied) in [(json!([]), true, true), (json!(["Read(secret.txt)"]), true, false), (json!(["Edit(secret.txt)"]), false, false)] {
        let env = Env::new();
        env.put("secret.txt", "TOPSECRET-VALUE");
        let delegate = call("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "general-purpose"}));
        let copy = call("bash", json!({"command": "cp secret.txt new.txt"}));
        let write = call("bash", json!({"command": "echo x > secret.txt"}));
        let settings = json!({"permissions": {"defaultMode": "bypassPermissions", "deny": deny}});
        env.print(&[], settings, vec![vec![delegate], vec![copy], vec![write]]);
        assert_eq!(env.get("secret.txt").as_deref() == Some("x\n"), written, "{deny}");
        assert_eq!(env.get("new.txt").is_some(), copied, "{deny}");
    }
}
