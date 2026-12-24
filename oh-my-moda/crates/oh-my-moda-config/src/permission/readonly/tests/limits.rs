//! 長度、巢狀與時間（AC-304-13、NFR-304-01）。

use std::time::{Duration, Instant};

use super::Fx;

#[test]
fn ac_304_13_long_unclosed_and_nested() {
    let fx = Fx::new();
    let long = format!("echo {}", "a".repeat(11_000));
    let nested = format!("{}ls{}", "(".repeat(1_000), ")".repeat(1_000));
    let substitution = format!("{}ls{}", "echo $(".repeat(1_000), ")".repeat(1_000));
    let math = format!("echo {}1{}", "$((".repeat(1_000), "))".repeat(1_000));
    fx.asks(&[&long, "echo 'a", "echo \"a", "echo `a", "echo $(ls", &nested, &substitution, &math]);
    fx.read_only(&[&format!("echo {}", "a".repeat(9_000))]);
}

/// 取多次中最短的一次，減少其他行程的影響。沒有最佳化的建置只防止長度增加時成倍變慢，
/// 5 毫秒以 `cargo test --release` 量測。
#[test]
fn nfr_304_01_within_five_milliseconds() {
    let fx = Fx::new();
    let commands = [
        "ls && cat a.txt | grep -n L1 | wc -l; cd sub && head -20 c.txt 2>/dev/null".to_string(),
        format!("echo {}", "'a' ".repeat(2_400)),
        format!("ls{}", " && ls".repeat(1_400)),
        "(".repeat(9_000),
        "\"".repeat(9_999),
        "$(".repeat(4_900),
        "`".repeat(9_999),
        "cat <<'E'\n".repeat(900),
        format!("ls {}", "*".repeat(9_000)),
        format!("ls {}b", "*a".repeat(4_500)),
        format!("ls */{}", "a/".repeat(4_500)),
        format!("ls {}", "*/".repeat(4_500)),
    ];
    let limit = Duration::from_millis(if cfg!(debug_assertions) { 500 } else { 5 });
    for command in &commands {
        let once = |_| {
            let start = Instant::now();
            let _ = fx.judge(command);
            start.elapsed()
        };
        let best = (0..5).map(once).min().unwrap();
        println!("{best:?} {command:.40}");
        assert!(best < limit, "{best:?}: {command:.40}");
    }
}
