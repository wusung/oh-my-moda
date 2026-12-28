//! SA-329（REQ-301 AC-301-05、14、15）：不附的檔案、數量上限與總量上限，檢查送給模型的請求。
#![cfg(unix)]

use crate::d114_support::Sandbox;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// 單一檔案讀取上限的環境變數（見 `tool/read/page.rs`）。
const MAX_TOKENS_ENV: &str = "CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS";
/// 模型清單：`moda` 的上下文上限 200K（AC-301-15）。
const MODELS: &str = r#"{"data":[{"id":"moda","context_window":200000}],"has_more":false}"#;
const REPLY: &str = r#"{"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;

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

/// 讀完一個 HTTP 請求，回傳（標頭，主體）。讀取不限連線數與主體大小。
fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 65536];
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).into_owned();
        let len = head
            .lines()
            .find_map(|line| line.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().to_owned()))
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        if buf.len() >= end + 4 + len {
            return Some((head, String::from_utf8_lossy(&buf[end + 4..end + 4 + len]).into_owned()));
        }
    }
}

/// 本機 stub：`GET` 回 200K 的模型清單，其餘請求回一般文字，並記下每個 POST 的主體。
fn stub_200k() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let posts = Arc::new(Mutex::new(Vec::new()));
    let seen = posts.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let Some((head, body)) = read_request(&mut stream) else { continue };
            let reply = if head.starts_with("GET ") {
                MODELS
            } else {
                seen.lock().unwrap().push(body);
                REPLY
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                reply.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, posts)
}

/// AC-301-15：40 個 100KB 檔案超過 200K 上限：沒有請求、結束碼 1、訊息含 `Prompt is too long`；
/// 同一會話以 `--continue` 送一般訊息成功，且請求不含大檔內容。
#[test]
fn ac15_total_over_the_limit_is_refused_and_the_session_continues() {
    let (port, posts) = stub_200k();
    let mut sb = Sandbox::new();
    sb.env("OMMD_BASE_URL", &format!("http://127.0.0.1:{port}"));
    // 單一檔案的讀取上限預設 25,000 tokens，100KB 文字會超過，所以放寬到能附上 100KB。
    sb.env(MAX_TOKENS_ENV, "200000");
    let run = sb.run(&["-p", "hello"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(posts.lock().unwrap().len(), 1);
    let mut prompt = String::new();
    for n in 0..40 {
        sb.write(&format!("proj/big{n}.txt"), &"word ".repeat(20_480));
        prompt.push_str(&format!("@big{n}.txt "));
    }
    let run = sb.run(&["-p", &prompt]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert!(run.stderr.contains("Prompt is too long"), "{}", run.stderr);
    assert_eq!(posts.lock().unwrap().len(), 1);
    let run = sb.run(&["--continue", "-p", "next"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let posts = posts.lock().unwrap();
    assert_eq!(posts.len(), 2);
    assert!(posts[1].contains("next") && !posts[1].contains("word word"), "{}", posts[1]);
}
