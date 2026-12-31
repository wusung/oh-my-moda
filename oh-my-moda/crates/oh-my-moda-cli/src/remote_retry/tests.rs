use super::*;

/// 每次失敗都立刻發生時的等待秒數，直到放棄。
fn delays(refused: impl Fn(usize) -> bool) -> Vec<u64> {
    let mut now = Instant::now();
    let mut retry = Retry::new(now);
    let mut out = Vec::new();
    while let Some(delay) = retry.after_failure(refused(out.len()), now) {
        now += delay;
        out.push(delay.as_secs());
    }
    out
}

#[test]
fn a_refusing_host_is_given_up_after_fifteen_seconds() {
    assert_eq!(delays(|_| true), [1, 2, 4, 8]);
}

#[test]
fn an_unreachable_host_is_retried_for_ten_minutes() {
    let all = delays(|_| false);
    assert_eq!(all[..6], [1, 2, 4, 8, 15, 15]);
    assert!((600..615).contains(&all.iter().sum::<u64>()), "{all:?}");
}

/// 只計算連續被拒絕的時間：中間有其他失敗就重新計算。
#[test]
fn only_consecutive_refusals_count() {
    // 第 0～3 次與第 5 次起被拒絕；第 4 次（第 15 秒）是其他失敗。
    assert_eq!(delays(|i| i != 4), [1, 2, 4, 8, 15, 15]);
}
