use super::*;
use std::time::Duration;

/// 單一測試：狀態為程序共用，不拆開以免並行互相影響。
#[test]
fn suffix_counts_down_and_is_cleared_with_the_line() {
    let notice = |ms| RetryNotice {
        reason: "HTTP 429".into(),
        delay: Duration::from_millis(ms),
        attempt: 3,
        max_attempts: 10,
        ..Default::default()
    };
    let line = ProgressLine::show();
    assert_eq!(progress_suffix(), "");
    show(&notice(8_000));
    assert_eq!(progress_suffix(), " · HTTP 429 · retrying in 8s · attempt 3/10");
    show(&notice(0));
    assert_eq!(progress_suffix(), "", "等待結束後不再顯示");
    show(&notice(8_000));
    drop(line);
    let _next = ProgressLine::show();
    assert_eq!(progress_suffix(), "", "中斷的提示不得殘留到下一條進度列");
}
