//! D-256：攔截程式增加的時間（NFR-328-01，L6）。只印出結果，平常略過；要以 release 建置在低負載時執行：
//! `cargo test --release -p oh-my-moda-cli --test d256_timing -- --ignored --nocapture`
#![cfg(target_os = "linux")]

#[allow(dead_code)]
mod d256_support;
#[allow(dead_code)]
mod sa314_support;

use d256_support::cases::{env, run_script};
use d256_support::{isolated, take_records};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn median(mut times: Vec<Duration>) -> f64 {
    times.sort();
    times[times.len() / 2].as_secs_f64() * 1000.0
}

/// 目標都是工作目錄內的一般檔案；兩種方式輪流執行，負載的影響相同。
#[test]
#[ignore = "量測，不是驗證"]
fn l6_time_added_to_each_rm() {
    isolated("l6_time_added_to_each_rm", || {
        let env = env();
        let guard = run_script(&env, "command -v rm").stdout.trim().to_string();
        assert!(guard.contains("/.ommd/rm-guard/"), "{guard}");
        println!("攔截程式 {:.1} MB", std::fs::metadata(&guard).unwrap().len() as f64 / 1e6);
        let one = vec!["f1".to_string()];
        let many: Vec<String> = (0..5000).map(|n| format!("file{n}")).collect();
        many.iter().chain(&one).for_each(|name| std::fs::write(env.at("work").join(name), "").unwrap());
        for (label, args, rounds) in [("1 個目標", &one, 200), ("5000 個目標", &many, 40)] {
            let mut times = [Vec::new(), Vec::new()];
            for _ in 0..rounds {
                for (i, program) in ["/usr/bin/rm", &guard].into_iter().enumerate() {
                    let start = Instant::now();
                    let status = Command::new(program).args(args).current_dir(env.at("work")).stdout(Stdio::null()).status().unwrap();
                    times[i].push(start.elapsed());
                    assert!(status.success());
                }
            }
            take_records();
            let [direct, guarded] = times.each_ref().map(|t| t.iter().min().unwrap().as_secs_f64() * 1000.0);
            println!("{label}：直接 {direct:.2} ms，攔截 {guarded:.2} ms，增加 {:.2} ms（最小值）", guarded - direct);
            let [direct, guarded] = times.map(median);
            println!("{label}：直接 {direct:.2} ms，攔截 {guarded:.2} ms，增加 {:.2} ms（中位數，各 {rounds} 次）", guarded - direct);
        }
        println!("負載 {}", std::fs::read_to_string("/proc/loadavg").unwrap().trim());
    });
}
