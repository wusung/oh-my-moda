//! SA-329（REQ-301 AC-301-05、14、15）：不附的檔案、數量上限與總量上限，檢查送給模型的請求。
#![cfg(unix)]

use crate::d114_support::Sandbox;
use std::time::{Duration, Instant};

/// 單一檔案讀取上限的環境變數（見 `tool/read/page.rs`）。
const MAX_TOKENS_ENV: &str = "CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS";
/// 附上內容時工具結果的開頭（見 `mentions/content.rs`）。
const READ_RESULT: &str = "Result of calling the read tool";

/// 執行一次 `-p`，回傳這次送出的請求與 stderr。
#[track_caller]
fn ask(sb: &Sandbox, args: &[&str]) -> (String, String) {
    let before = sb.requests().len();
    let run = sb.run(args);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    (sb.requests()[before..].concat(), run.stderr)
}

/// AC-301-05：不存在、二進位、300KB 文字檔、FIFO 都不附，5 秒內送出，結束碼 0。
#[test]
fn ac05_unattachable_references_do_not_block_the_request() {
    let sb = Sandbox::new();
    sb.write("proj/big.txt", &"word ".repeat(60_000));
    std::fs::write(sb.path("proj/bin.dat"), [0u8, 1, 2, 0, 255]).unwrap();
    let fifo = sb.path("proj/pipe");
    let status = std::process::Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(status.success());
    let started = Instant::now();
    let (sent, _) = ask(&sb, &["-p", "@nofile.txt @bin.dat @big.txt @pipe"]);
    assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
    assert!(sent.contains("@nofile.txt") && !sent.contains(READ_RESULT), "{sent}");
}

/// AC-301-14：120 個小檔只含前 100 個，stderr 恰一行警告；60 個不存在加 120 個小檔，含前 40 個小檔。
#[test]
fn ac14_first_hundred_references_are_sent_with_one_warning() {
    let sb = Sandbox::new();
    let mut prompt = String::new();
    for n in 0..120 {
        sb.write(&format!("proj/f{n}"), &format!("body-{n};"));
        prompt.push_str(&format!("@f{n} "));
    }
    let (sent, stderr) = ask(&sb, &["-p", &prompt]);
    assert!(sent.contains("body-99;") && !sent.contains("body-100;"), "{stderr}");
    assert_eq!(stderr.lines().filter(|line| line.contains("first 100 of 120 @ references")).count(), 1, "{stderr}");

    let sb = Sandbox::new();
    let mut prompt = String::new();
    for n in 0..60 {
        prompt.push_str(&format!("@none{n} "));
    }
    for n in 0..120 {
        sb.write(&format!("proj/f{n}"), &format!("body-{n};"));
        prompt.push_str(&format!("@f{n} "));
    }
    let (sent, stderr) = ask(&sb, &["-p", &prompt]);
    assert!(sent.contains("body-39;") && !sent.contains("body-40;"), "{sent}");
    assert_eq!(stderr.lines().filter(|line| line.contains("first 100 of 180 @ references")).count(), 1, "{stderr}");
}

/// AC-301-15：40 個 100KB 檔案超過上限：沒有請求、結束碼 1、訊息含 `Prompt is too long`；`--continue` 送一般訊息成功。
#[test]
fn ac15_total_over_the_limit_is_refused_and_the_session_continues() {
    let mut sb = Sandbox::new();
    // 單一檔案的讀取上限預設 25,000 tokens，100KB 文字會超過，所以放寬到能附上 100KB。
    sb.env(MAX_TOKENS_ENV, "200000");
    ask(&sb, &["-p", "hello"]);
    let mut prompt = String::new();
    for n in 0..40 {
        sb.write(&format!("proj/big{n}.txt"), &"word ".repeat(20_480));
        prompt.push_str(&format!("@big{n}.txt "));
    }
    let before = sb.requests().len();
    let run = sb.run(&["-p", &prompt]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert!(run.stderr.contains("Prompt is too long"), "{}", run.stderr);
    assert_eq!(sb.requests().len(), before);
    let (sent, _) = ask(&sb, &["--continue", "-p", "next"]);
    assert!(sent.contains("next"), "{sent}");
}
