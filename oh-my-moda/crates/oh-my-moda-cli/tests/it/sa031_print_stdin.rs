//! SA-031 第 1 批（REQ-031 FR-031-02、06、07）：`-p` 合併位置參數與 stdin、3 秒等待上限、`--output-format` 的值。
//! 以送給模型的請求判定，不看回答。
#![cfg(unix)]

use crate::d114_support::Sandbox;
use std::fs::File;
use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Stdio};
use std::time::{Duration, Instant};

const WARNING: &str = "Warning: no stdin data received in 3s, proceeding without it.";
const NO_INPUT: &str = "Error: Input must be provided either through stdin or as a prompt argument when using --print";

fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    sb.trust(&["proj"]);
    sb
}

/// 模型請求中，最後一則使用者訊息的文字。
fn sent(sb: &Sandbox) -> Vec<String> {
    let texts = |body: &serde_json::Value| {
        let last = body["messages"].as_array()?.iter().rev().find(|m| m["role"] == "user")?["content"].clone();
        Some(match last {
            serde_json::Value::Array(blocks) => blocks.last()?["text"].as_str()?.to_string(),
            other => other.as_str()?.to_string(),
        })
    };
    sb.requests().iter().filter_map(|r| r.split_once('{')).filter_map(|(_, b)| serde_json::from_str(&format!("{{{b}")).ok()).filter_map(|b| texts(&b)).collect()
}

struct Piped {
    child: Child,
    stdin: Option<ChildStdin>,
    start: Instant,
}

struct Done {
    code: Option<i32>,
    stdout: String,
    stderr: String,
    took: Duration,
}

/// stdin 是開著的管線。
fn piped(sb: &Sandbox, args: &[&str]) -> Piped {
    let start = Instant::now();
    let mut child = sb.command(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let stdin = child.stdin.take();
    Piped { child, stdin, start }
}

impl Piped {
    fn write(&mut self, text: &str) {
        self.stdin.as_mut().unwrap().write_all(text.as_bytes()).unwrap();
    }

    fn close(&mut self) {
        self.stdin = None;
    }

    /// 等到結束；stdin 若還開著就一直開到最後。
    fn done(mut self) -> Done {
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            if self.start.elapsed() > Duration::from_secs(60) {
                self.child.kill().unwrap();
                panic!("60 秒內沒有結束");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let took = self.start.elapsed();
        let (mut stdout, mut stderr) = (String::new(), String::new());
        self.child.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
        self.child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
        Done { code: status.code(), stdout, stderr, took }
    }
}

fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// AC-031-01、02：位置參數在前，stdin 原樣接在後面。
#[test]
fn the_argument_and_stdin_are_both_sent() {
    for (args, expected) in [(&["-p", "go"][..], "go\nPIPED-CTX\n"), (&["-p"], "PIPED-CTX\n")] {
        let sb = sandbox();
        let mut run = piped(&sb, args);
        run.write("PIPED-CTX\n");
        run.close();
        let done = run.done();
        assert_eq!((done.code, sent(&sb)), (Some(0), vec![expected.to_string()]), "{args:?}：{}", done.stderr);
        assert!(!done.stderr.contains("Warning: no stdin"), "{}", done.stderr);
    }
}

/// AC-031-14：管線開著沒有資料時，3 秒後只送位置參數；警告不進 stdout。
#[test]
fn an_open_pipe_without_data_is_given_up_after_three_seconds() {
    let sb = sandbox();
    let done = piped(&sb, &["-p", "go", "--output-format", "json"]).done();
    assert_eq!((done.code, sent(&sb)), (Some(0), vec!["go".to_string()]), "{}", done.stderr);
    assert!(done.stderr.contains(WARNING), "{}", done.stderr);
    assert!(done.took >= Duration::from_secs(3), "{:?}", done.took);
    let result: serde_json::Value = serde_json::from_str(done.stdout.trim()).unwrap_or_else(|e| panic!("{e}：{}", done.stdout));
    assert_eq!(result["type"], "result");
}

/// AC-031-15、17：收到第一筆資料之後一直等到關閉，沒有上限。
#[test]
fn after_the_first_data_it_waits_for_the_end() {
    let sb = sandbox();
    let mut run = piped(&sb, &["-p", "go"]);
    pause(500);
    run.write("AA\n");
    pause(4500);
    assert!(sent(&sb).is_empty(), "關閉之前不得送出：{:?}", sent(&sb));
    run.write("BB\n");
    run.close();
    let done = run.done();
    assert_eq!((done.code, sent(&sb)), (Some(0), vec!["go\nAA\nBB\n".to_string()]), "{}", done.stderr);
    assert!(!done.stderr.contains("Warning: no stdin"), "{}", done.stderr);
}

/// AC-031-18：沒有位置參數又等不到資料：不送請求，先印警告再印錯誤，結束碼 1。
#[test]
fn no_argument_and_no_data_fails() {
    let sb = sandbox();
    let done = piped(&sb, &["-p"]).done();
    assert_eq!((done.code, sb.requests().len()), (Some(1), 0), "{}", done.stderr);
    let (warning, error) = (done.stderr.find(WARNING), done.stderr.find(NO_INPUT));
    assert!(warning.is_some() && warning < error, "{}", done.stderr);
}

/// AC-031-19：檔案、`/dev/null` 與已關閉的 stdin 立即得到資料或 EOF，不等待也不警告。
#[test]
fn files_and_closed_stdin_do_not_wait() {
    for kind in ["file", "null", "closed"] {
        let sb = sandbox();
        sb.write("in.txt", "FROM-FILE\n");
        let mut cmd = sb.command(&["-p", "go"]);
        match kind {
            "file" => drop(cmd.stdin(File::open(sb.path("in.txt")).unwrap())),
            "null" => drop(cmd.stdin(Stdio::null())),
            _ => {
                use std::os::unix::process::CommandExt;
                // SAFETY: fork 之後只呼叫 async-signal-safe 的 close
                unsafe { cmd.pre_exec(|| { libc::close(0); Ok(()) }) };
            }
        }
        let start = Instant::now();
        let out = cmd.output().unwrap();
        let (took, stderr) = (start.elapsed(), String::from_utf8_lossy(&out.stderr).into_owned());
        let expected = if kind == "file" { "go\nFROM-FILE\n" } else { "go" };
        assert_eq!((out.status.code(), sent(&sb)), (Some(0), vec![expected.to_string()]), "{kind}：{stderr}");
        assert!(!stderr.contains("Warning: no stdin") && took < Duration::from_secs(3), "{kind}：{took:?} {stderr}");
    }
}

/// 本機處理的用量指令不讀 stdin：它略過端點的信任檢查，不得因為 stdin 有內容而變成送給模型的訊息。
#[test]
fn local_usage_commands_ignore_stdin() {
    let sb = sandbox();
    let mut run = piped(&sb, &["-p", "/usage"]);
    run.write("PIPED\n");
    let done = run.done(); // stdin 沒有關閉也會結束
    assert_eq!((done.code, sent(&sb).len()), (Some(0), 0), "{}", done.stderr);
    assert!(done.took < Duration::from_secs(3) && !done.stderr.contains("Warning: no stdin"), "{:?} {}", done.took, done.stderr);
}

/// AC-031-11、12：無效值以 1 結束；沒有 `-p` 時有效值不報錯。
#[test]
fn output_format_values() {
    let sb = sandbox();
    let run = sb.run(&["-p", "go", "--output-format", "yaml"]);
    assert_eq!((run.code, sb.requests().len()), (Some(1), 0));
    let message = "error: option '--output-format <format>' argument 'yaml' is invalid. Allowed choices are text, json, stream-json.";
    assert_eq!(run.stderr.trim(), message);
    let run = sb.run(&["--output-format", "json"]);
    assert!(run.stderr.contains("no prompt given and stdin is not a terminal"), "照一般互動啟動處理：{}", run.stderr);
}
