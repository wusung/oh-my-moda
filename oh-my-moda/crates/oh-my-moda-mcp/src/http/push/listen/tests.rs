use super::{Ack, Subscription};
use serde_json::{json, Value};

fn ack(notifications: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "notifications/subscriptions/acknowledged",
        "params": {"_meta": {"io.modelcontextprotocol/subscriptionId": 1}, "notifications": notifications},
    })
}

/// 第一次確認不需要重新列出工具，之後每次都需要。
#[test]
fn only_later_confirmations_ask_for_a_new_list() {
    let mut subscription = Subscription::default();
    let confirmed = ack(json!({"toolsListChanged": true}));
    assert_eq!(subscription.acknowledged(&confirmed), Some(Ack::First));
    assert_eq!(subscription.acknowledged(&confirmed), Some(Ack::Again));
    assert_eq!(subscription.acknowledged(&confirmed), Some(Ack::Again));
}

/// 沒有答應的確認不算訂閱成功：之後的確認仍是第一次。
#[test]
fn unsupported_notifications_are_declined() {
    let mut subscription = Subscription::default();
    for notifications in [json!({}), json!({"toolsListChanged": false}), json!({"promptsListChanged": true}), Value::Null] {
        assert_eq!(subscription.acknowledged(&ack(notifications.clone())), Some(Ack::Declined), "{notifications}");
    }
    assert_eq!(subscription.acknowledged(&ack(json!({"toolsListChanged": true}))), Some(Ack::First));
}

/// 其他訊息不是確認；清單變動通知本身不帶 `toolsListChanged`。
#[test]
fn other_messages_are_not_confirmations() {
    let mut subscription = Subscription::default();
    for frame in [
        json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed", "params": {"_meta": {}}}),
        json!({"jsonrpc": "2.0", "id": 1, "result": {"resultType": "complete"}}),
        json!("text"),
    ] {
        assert_eq!(subscription.acknowledged(&frame), None, "{frame}");
    }
}
