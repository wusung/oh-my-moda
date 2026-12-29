use super::{Link, LinkState, RECONNECT_DELAYS};

#[test]
fn waits_double_from_one_second() {
    assert_eq!(RECONNECT_DELAYS.map(|d| d.as_secs()), [1, 2, 4, 8, 16]);
}

#[test]
fn only_a_connected_link_starts_reconnecting() {
    let link = Link::default();
    let start = || link.change(&[LinkState::Connected], LinkState::Reconnecting);
    assert!(start());
    assert!(!start(), "同一時間只有一個重連工作");
    assert!(link.change(&[LinkState::Reconnecting], LinkState::Failed));
    assert!(!start(), "放棄後不再啟動背景重連");
    assert_eq!(link.get(), LinkState::Failed);
    assert!(link.change(&[LinkState::Failed], LinkState::Connected));
    assert!(start(), "恢復後再次斷線可以重連");
}
