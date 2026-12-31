use super::*;
use oh_my_moda_mcp::EventUpdate;
use serde_json::json;

fn abort_handle() -> AbortHandle {
    tokio::spawn(async {}).abort_handle()
}

#[tokio::test]
async fn multiple_events_merge_into_one_notification() {
    let sub = Subscriptions::new();
    assert!(sub.register("evt_1", "ci", "build.finished", "builds of main", abort_handle()));
    sub.push_event("evt_1", EventUpdate::Event(json!({"eventId": "1", "data": {"a": 1}})));
    sub.push_event("evt_1", EventUpdate::Event(json!({"eventId": "2", "data": {"a": 2}})));
    let notifs = sub.take_for_main();
    assert_eq!(notifs.len(), 1);
    assert_eq!(notifs[0].matches("<event>").count(), 2);
    assert!(notifs[0].contains("\"a\":1"));
    assert!(notifs[0].contains("\"a\":2"));
}

#[tokio::test]
async fn over_limit_drops_oldest_and_counts() {
    let sub = Subscriptions::new();
    assert!(sub.register("evt_1", "ci", "build.finished", "builds of main", abort_handle()));
    for i in 0..51u64 {
        sub.push_event("evt_1", EventUpdate::Event(json!({"i": i})));
    }
    let notifs = sub.take_for_main();
    assert_eq!(notifs.len(), 1);
    assert_eq!(notifs[0].matches("<event>").count(), 50);
    assert!(notifs[0].contains("1 earlier events were dropped"));
    assert!(!notifs[0].contains("\"i\":0"));
    assert!(notifs[0].contains("\"i\":50"));
}

#[tokio::test]
async fn error_notified_once_until_active() {
    let sub = Subscriptions::new();
    assert!(sub.register("evt_1", "ci", "build.finished", "builds of main", abort_handle()));
    sub.push_event("evt_1", EventUpdate::Error("boom".into()));
    sub.push_event("evt_1", EventUpdate::Error("boom2".into()));
    let notifs = sub.take_for_main();
    assert_eq!(notifs.len(), 1);
    assert!(notifs[0].contains("boom"));
    assert!(!notifs[0].contains("boom2"));
    sub.push_event("evt_1", EventUpdate::Active);
    sub.push_event("evt_1", EventUpdate::Error("boom3".into()));
    let notifs2 = sub.take_for_main();
    assert_eq!(notifs2.len(), 1);
    assert!(notifs2[0].contains("boom3"));
}

#[tokio::test]
async fn stopped_removed_after_take() {
    let sub = Subscriptions::new();
    assert!(sub.register("evt_1", "ci", "build.finished", "builds of main", abort_handle()));
    sub.set_stopped("evt_1", "the server does not offer this event");
    let notifs = sub.take_for_main();
    assert_eq!(notifs.len(), 1);
    assert!(notifs[0].contains("[Subscription stopped: the server does not offer this event]"));
    assert!(!sub.running_main());
    let notifs2 = sub.take_for_main();
    assert_eq!(notifs2.len(), 0);
}

#[tokio::test]
async fn stop_all_clears() {
    let sub = Subscriptions::new();
    assert!(sub.register("evt_1", "ci", "build.finished", "builds of main", abort_handle()));
    assert!(sub.register("evt_2", "ci2", "deploy.finished", "deploys", abort_handle()));
    assert!(sub.running_main());
    sub.stop_all();
    assert!(!sub.running_main());
    assert!(!sub.wakes_main());
}

#[tokio::test]
async fn escape_special_characters() {
    let sub = Subscriptions::new();
    assert!(sub.register("evt_1", "ci&<>", "build@finished", "a&b<c>d", abort_handle()));
    sub.set_stopped("evt_1", "reason&<>");
    let notifs = sub.take_for_main();
    assert_eq!(notifs.len(), 1);
    assert!(notifs[0].contains("ci&amp;&lt;&gt;"));
    assert!(notifs[0].contains("build&#64;finished"));
    assert!(notifs[0].contains("a&amp;b&lt;c&gt;d"));
    assert!(notifs[0].contains("[Subscription stopped: reason&amp;&lt;&gt;]"));
}
