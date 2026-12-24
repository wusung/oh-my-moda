//! 長度、巢狀與時間（AC-304-13、NFR-304-01）。

use std::time::Duration;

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

/// 目前執行緒用掉的 CPU 時間；不受其他行程影響。
fn cpu_time() -> Duration {
    let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: 指標有效。
    assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut now) }, 0);
    Duration::new(now.tv_sec as u64, now.tv_nsec as u32)
}

/// 取多次中最短的一次。沒有最佳化的建置只防止長度增加時成倍變慢，上限以 `cargo test --release` 量測。
fn within(millis: u64, commands: &[String]) {
    let fx = Fx::new();
    let limit = Duration::from_millis(if cfg!(debug_assertions) { 500 } else { millis });
    for command in commands {
        let once = |_| {
            let start = cpu_time();
            let _ = fx.judge(command);
            cpu_time() - start
        };
        let best = (0..5).map(once).min().unwrap();
        println!("{best:?} {command:.40}");
        assert!(best < limit, "{best:?}: {command:.40}");
    }
}

#[test]
fn nfr_304_01_within_five_milliseconds() {
    within(5, &[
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
        format!("ls {}", "a/".repeat(4_900)),
    ]);
}

/// NFR-304-01 不含檔案系統展開；大量深路徑的時間仍要有上限。
#[test]
fn nfr_304_01_many_deep_paths_are_bounded() {
    within(100, &[
        format!("ls {}", format!("{} ", "a/".repeat(39)).repeat(120)),
        format!("ls {}", format!("{} ", "*/".repeat(39)).repeat(120)),
    ]);
}
