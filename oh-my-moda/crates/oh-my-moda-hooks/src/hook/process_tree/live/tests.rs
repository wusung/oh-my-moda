use super::*;

/// 用滿時不 panic，之後的登記是空的；釋放後可再使用。
#[test]
fn d188_full_registry_does_not_panic() {
    // 超過 pid 上限的值，不會對應到任何行程；本測試不呼叫 kill_live_trees。
    let base = i32::MAX as u32 - 2 * CAPACITY as u32;
    let held: Vec<Slot> = (0..CAPACITY as u32 + 8).map(|i| Slot::claim(Some(base + i))).collect();
    assert!(held.iter().filter(|s| s.0.is_some()).count() <= CAPACITY);
    assert!(held.last().is_some_and(|s| s.0.is_none()));
    drop(held);
    assert!(Slot::claim(Some(base)).0.is_some());
}
