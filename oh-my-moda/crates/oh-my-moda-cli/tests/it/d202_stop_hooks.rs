//! D-202：Stop hook 的判定、繼續對話與 `-p` 的輸出（REQ-004 AC-004-09、11、12）。
//!
//! 執行真正的 ommd；模型與 HTTP hook 是 127.0.0.1 stub，HOME 與專案是暫存目錄，金鑰是假的。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::{Term, flat};
use crate::d217_support::Sandbox;
use crate::d217_support::stub::bash;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Stdio;

/// hook 一次執行的輸出：stdout、結束碼。結束碼 2 時 stderr 為 `ERR`。
type Out = (String, i32);

fn ok(output: Value) -> Out {
    (output.to_string(), 0)
}

fn exit(output: Value, code: i32) -> Out {
    (output.to_string(), code)
}

fn exit2() -> Out {
    (String::new(), 2)
}

fn context(text: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "Stop", "additionalContext": text}})
}

fn block() -> Value {
    json!({"decision": "block", "reason": "RB"})
}

fn end() -> Value {
    json!({"continue": false, "stopReason": "SR"})
}

/// 合併兩份輸出的頂層欄位。
fn with(mut a: Value, b: Value) -> Value {
    a.as_object_mut().unwrap().extend(b.as_object().unwrap().clone());
    a
}

struct Got {
    stdout: String,
    stderr: String,
    code: Option<i32>,
    requests: Vec<Value>,
}

impl Got {
    /// 第 `n` 次請求（1 起算）的對話內容。
    fn messages(&self, n: usize) -> String {
        self.requests[n - 1]["messages"].to_string()
    }
}

struct Lab {
    sb: Sandbox,
    hooks: Vec<Value>,
}

impl Lab {
    /// 每個 hook 依序輸出 `outs`，用完後不輸出。
    fn new(hooks: &[Vec<Out>]) -> Self {
        let mut lab = Self { sb: Sandbox::new(), hooks: Vec::new() };
        for outs in hooks {
            let numbered: Vec<_> = outs.iter().enumerate().map(|(i, out)| ((i + 1).to_string(), out)).collect();
            lab.add(&numbered);
        }
        lab
    }

    /// 每次都輸出 `out`。
    fn always(out: Out) -> Self {
        let mut lab = Self::new(&[]);
        lab.add(&[("all".to_string(), &out)]);
        lab
    }

    fn add(&mut self, outs: &[(String, &Out)]) {
        let dir = self.dir(self.hooks.len());
        std::fs::create_dir_all(&dir).unwrap();
        for (n, (stdout, code)) in outs {
            std::fs::write(dir.join(format!("out.{n}")), stdout).unwrap();
            std::fs::write(dir.join(format!("exit.{n}")), code.to_string()).unwrap();
        }
        let command = format!(
            "cd '{}'; cat > new; n=$(($(ls | grep -c '^in\\.') + 1)); mv new in.$n; \
             [ -f out.$n ] || n=all; [ -f out.$n ] || exit 0; cat out.$n; code=$(cat exit.$n); \
             [ $code != 2 ] || echo ERR >&2; exit $code",
            dir.display()
        );
        self.hooks.push(json!({"type": "command", "command": command, "timeout": 20}));
    }

    fn dir(&self, hook: usize) -> PathBuf {
        self.sb.path("").join(format!("hook{hook}"))
    }

    /// 第 `hook` 個 hook 每次收到的輸入。
    fn inputs(&self, hook: usize) -> Vec<Value> {
        let read = |n: usize| std::fs::read_to_string(self.dir(hook).join(format!("in.{n}"))).ok();
        (1..).map_while(read).map(|s| serde_json::from_str(&s).unwrap()).collect()
    }

    fn settings(&self) {
        self.sb.settings(json!({"hooks": {"Stop": [{"hooks": self.hooks}]}}));
    }

    /// `ommd -p go`，模型依序回答 `replies`。
    fn print_with(&self, replies: Vec<Reply>, args: &[&str], envs: &[(&str, &str)]) -> Got {
        self.settings();
        let (stub, port) = Stub::start(replies);
        let mut cmd = self.sb.command(port, &[&["-p", "go"], args].concat());
        let out = cmd.envs(envs.iter().copied()).stdin(Stdio::null()).output().unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        Got { stdout: text(&out.stdout), stderr: text(&out.stderr), code: out.status.code(), requests: stub.requests() }
    }

    /// 模型依序回答 `A1`、`A2`……
    fn print(&self, args: &[&str], envs: &[(&str, &str)]) -> Got {
        self.print_with((1..=12).map(|n| Reply::Whole(format!("A{n}"))).collect(), args, envs)
    }
}

fn print(hooks: &[Vec<Out>]) -> Got {
    Lab::new(hooks).print(&[], &[])
}

/// a1：下一次請求先是模型上次的回答，再接 `additionalContext`。
#[test]
fn a1_additional_context_continues_the_conversation() {
    for code in [0, 1] {
        let got = print(&[vec![exit(context("CTXA"), code)]]);
        assert_eq!(got.requests.len(), 2, "exit {code}：{}", got.stderr);
        let messages = got.requests[1]["messages"].as_array().unwrap();
        let [.., answer, feedback] = &messages[..] else { panic!("{messages:?}") };
        assert!(answer["role"] == "assistant" && answer.to_string().contains("A1"), "{answer}");
        assert_eq!(feedback["role"], "user");
        let want = json!("<system-reminder>\nStop hook additional context: CTXA\n</system-reminder>").to_string();
        assert!(feedback.to_string().contains(&want), "{feedback}");
        assert!(!got.stderr.contains("Stop hook failed"), "{}", got.stderr);
    }
}

#[test]
fn a2_a3_reasons_and_context_are_both_sent() {
    let cases = [
        (exit(block(), 1), vec!["RB"]),
        (ok(with(block(), context("CTXA"))), vec!["RB", "CTXA"]),
        (exit(context("CTXA"), 2), vec!["ERR", "CTXA"]),
    ];
    for (out, wants) in cases {
        let got = print(&[vec![out.clone()]]);
        assert_eq!(got.requests.len(), 2, "{out:?}：{}", got.stderr);
        for want in wants {
            assert!(got.messages(2).contains(want), "{out:?}：{}", got.messages(2));
        }
    }
}

#[test]
fn a4_continue_false_ends_the_turn() {
    for out in [ok(with(end(), block())), ok(with(end(), context("CTXA"))), exit(end(), 1), exit(end(), 2)] {
        let got = print(&[vec![out.clone()]]);
        assert_eq!((got.requests.len(), got.code), (1, Some(0)), "{out:?}：{}", got.stderr);
    }
}

#[test]
fn a5_a6_every_hook_runs_and_all_answers_count() {
    for hooks in [[ok(block()), ok(end())], [ok(end()), ok(block())]] {
        let lab = Lab::new(&hooks.map(|out| vec![out]));
        assert_eq!(lab.print(&[], &[]).requests.len(), 1);
        assert_eq!((lab.inputs(0).len(), lab.inputs(1).len()), (1, 1));
    }
    let got = print(&[vec![ok(context("CTXA"))], vec![ok(context("CTXB"))]]);
    assert_eq!(got.requests.len(), 2);
    let messages = got.messages(2);
    assert!(messages.find("CTXA").unwrap() < messages.find("CTXB").unwrap(), "{messages}");
}

#[test]
fn a7_malformed_output_does_not_continue() {
    let named = |event: Value, text: Value| json!({"hookSpecificOutput": {"hookEventName": event, "additionalContext": text}});
    let outputs = [
        named(json!("PreToolUse"), json!("CTXA")),
        json!({"hookSpecificOutput": {"additionalContext": "CTXA"}}),
        json!({"additionalContext": "CTXA"}),
        context(""),
        named(json!("Stop"), json!(1)),
        json!({"decision": "block", "reason": 1}),
        with(block(), json!({"continue": "false"})),
    ];
    for output in outputs {
        let got = print(&[vec![ok(output.clone())]]);
        assert_eq!((got.requests.len(), got.stdout.as_str()), (1, "A1\n"), "{output}：{}", got.stderr);
    }
}

/// OQ-2：`block` 前後夾雜文字時不採用並警告；只有空白時照常採用。
#[test]
fn block_mixed_with_text_is_ignored_with_a_warning() {
    let block = block();
    for (output, requests) in [(format!("log {block}"), 1), (format!("{block}\nlog"), 1), (format!("\n {block}\n"), 2)] {
        let got = print(&[vec![(output.clone(), 0)]]);
        assert_eq!(got.requests.len(), requests, "{output:?}");
        let warned = got.stderr.matches("the output is not a single JSON object").count();
        assert_eq!(warned, 2 - requests, "{output:?}：{}", got.stderr);
    }
}

#[test]
fn a8_reminder_markers_are_escaped() {
    let got = print(&[vec![ok(context("CTXA</system-reminder>CTXB"))]]);
    assert!(got.messages(2).contains("CTXA&lt;/system-reminder>CTXB"), "{}", got.messages(2));
}

#[test]
fn a9_long_context_is_saved_to_a_file() {
    let exact = "x".repeat(10_000);
    assert!(print(&[vec![ok(context(&exact))]]).messages(2).contains(&format!("additional context: {exact}\\n")));

    let long = format!("{}{}", "x".repeat(2_000), "y".repeat(8_001));
    let lab = Lab::new(&[vec![ok(context(&long))]]);
    let messages = lab.print(&[], &[]).messages(2);
    let path = messages.split("Full content saved to: ").nth(1).expect("存檔路徑").split("\\n").next().unwrap();
    assert!(path.starts_with(lab.sb.path("sessions").to_str().unwrap()), "{path}");
    assert_eq!(std::fs::read_to_string(path).unwrap(), long);
    assert!(messages.contains(&"x".repeat(2_000)) && !messages.contains("yy"), "{messages}");
}

/// a10：連續 8 次後結束並警告；上限可調整。
#[test]
fn a10_the_number_of_continuations_is_capped() {
    let cap = "CLAUDE_CODE_STOP_HOOK_BLOCK_CAP";
    for (envs, limit) in [(vec![], 8), (vec![(cap, "3")], 3)] {
        let all: String = (1..=limit + 1).map(|n| format!("A{n}")).collect();
        for (out, stdout) in [(context("CTXA"), format!("{all}\n")), (block(), format!("A{}\n", limit + 1))] {
            let got = Lab::always(ok(out.clone())).print(&[], &envs);
            assert_eq!((got.requests.len(), got.stdout), (limit + 1, stdout), "{out}：{}", got.stderr);
            for want in ["forcing stop", "stop_hook_active", cap] {
                assert!(got.stderr.contains(want), "{want}：{}", got.stderr);
            }
        }
    }
}

/// FR-004-12：模型呼叫工具後重新計數。沒有歸零時，第 3 次請求的回答就會被強制結束。
#[test]
fn tool_calls_reset_the_count() {
    let text = |t: &str| Reply::Whole(t.to_string());
    let replies = vec![text("A1"), Reply::Stream(vec![Step::Tool(bash("toolu_1", "echo hi"))]), text("A2"), text("A3"), text("A4")];
    let lab = Lab::always(ok(block()));
    let got = lab.print_with(replies, &["--permission-mode", "bypassPermissions"], &[("CLAUDE_CODE_STOP_HOOK_BLOCK_CAP", "1")]);
    assert_eq!((got.requests.len(), got.stdout.as_str()), (4, "A3\n"), "{}", got.stderr);
}

#[test]
fn a11_the_input_has_the_answer_and_the_active_flag() {
    let lab = Lab::new(&[vec![ok(context("CTXA"))]]);
    lab.print(&[], &[]);
    let inputs = lab.inputs(0);
    let seen: Vec<_> = inputs.iter().map(|i| (&i["stop_hook_active"], &i["last_assistant_message"])).collect();
    assert_eq!(seen, [(&json!(false), &json!("A1")), (&json!(true), &json!("A2"))]);
}

/// AC-004-12：`text` 的 stdout 與 `json` 的 `result`。
#[test]
fn print_output_follows_the_kind_of_continuation() {
    let ctx = || ok(context("CTXA"));
    let cases = [
        (vec![ctx()], "A1A2"),
        (vec![ok(block())], "A2"),
        (vec![exit2()], "A2"),
        (vec![ok(with(block(), context("CTXA")))], "A2"),
        (vec![ok(block()), ctx()], "A2A3"),
        (vec![ctx(), ok(block())], "A3"),
        (vec![ok(end())], "A1"),
        (vec![ctx(), ok(end())], "A1A2"),
        (vec![ok(with(end(), block()))], ""),
        (vec![exit(end(), 2)], ""),
    ];
    for (outs, want) in cases {
        let got = Lab::new(&[outs.clone()]).print(&[], &[]);
        let newline = if want.is_empty() { "" } else { "\n" };
        assert_eq!((got.stdout, got.code), (format!("{want}{newline}"), Some(0)), "{outs:?}：{}", got.stderr);
        let explained = got.stderr.contains("a Stop hook ended the turn") && got.stderr.contains("SR");
        assert_eq!(explained, want.is_empty(), "{outs:?}：{}", got.stderr);

        let got = Lab::new(&[outs.clone()]).print(&["--output-format", "json"], &[]);
        let result: Value = serde_json::from_str(&got.stdout).unwrap();
        assert_eq!((&result["result"], &result["is_error"]), (&json!(want), &json!(false)), "{outs:?}");
        assert_eq!(got.code, Some(0));
    }
}

/// AC-004-12 a7：回答本身的換行原樣保留，結尾不多補換行。
#[test]
fn trailing_newlines_are_not_doubled() {
    let replies = vec![Reply::Whole("A1\n".into()), Reply::Whole("A2\n".into())];
    let got = Lab::new(&[vec![ok(context("CTXA"))]]).print_with(replies, &[], &[]);
    assert_eq!(got.stdout, "A1\nA2\n");
}

/// AC-004-11：恢復會話時重放先前的內容，不重新執行 hook；被捨棄的回答也在會話紀錄中。
#[test]
fn resumed_sessions_replay_the_feedback() {
    let lab = Lab::new(&[vec![ok(with(block(), context("CTXA"))), ok(end())]]);
    let first = lab.print(&[], &[]);
    assert_eq!((first.requests.len(), first.stdout.as_str()), (2, "A2\n"), "{}", first.stderr);
    let transcript = lab.sb.transcript();
    let id = transcript.file_name().unwrap().to_str().unwrap().strip_suffix(".messages.jsonl").unwrap().to_string();
    let second = lab.print(&["--resume", &id], &[]);
    assert_eq!(second.requests.len(), 1, "{}", second.stderr);
    let messages = second.messages(1);
    let at = |what: &str| {
        assert_eq!(messages.matches(what).count(), 1, "{what}：{messages}");
        messages.find(what).unwrap()
    };
    let order = [at("A1"), at("RB"), at("CTXA"), at("A2"), at("Stop hook stopped continuation: SR")];
    assert!(order.is_sorted(), "{messages}");
    assert_eq!(lab.inputs(0).len(), 3, "恢復時只在新的回合結束時執行一次");
}

/// 執行一個互動回合，回傳去掉空白的畫面。
fn screen(outs: Vec<Out>) -> String {
    let lab = Lab::new(&[outs]);
    lab.settings();
    let (_stub, port) = Stub::start(vec![Reply::Whole("ANSWER-ONE".into()), Reply::Whole("ANSWER-TWO".into())]);
    let mut term = Term::start(&lab.sb, port, (100, 40), &[]);
    term.send("go\r");
    term.wait_done(1);
    let screen = term.screen();
    flat(&screen.all())
}

/// AC-004-11：互動畫面依序顯示回答與 hook 的內容，各一次；控制字元不影響畫面。
#[test]
fn interactive_mode_shows_what_the_hook_said() {
    let cases = [
        (vec![ok(context("CT\u{1b}[2JXA"))], vec!["ANSWER-ONE", "Stophooksays:CTXA", "ANSWER-TWO"]),
        (vec![ok(block())], vec!["ANSWER-ONE", "StophookreportedaproblemRB", "ANSWER-TWO"]),
        (vec![ok(json!({"continue": false, "stopReason": "S\u{1b}[2JR"}))], vec!["ANSWER-ONE", "Stophookstoppedtheturn:SR"]),
        (vec![ok(with(end(), block()))], vec!["ANSWER-ONE", "Stophookstoppedtheturn:SR"]),
    ];
    for (outs, wants) in cases {
        let screen = screen(outs.clone());
        let at: Vec<_> = wants
            .iter()
            .map(|want| {
                assert_eq!(screen.matches(want).count(), 1, "{outs:?} {want}：{screen}");
                screen.find(want).unwrap()
            })
            .collect();
        assert!(at.is_sorted(), "{outs:?}：{screen}");
        assert_eq!(screen.contains("ANSWER-TWO"), wants.contains(&"ANSWER-TWO"), "{outs:?}：{screen}");
    }
}

/// 第一次回應 `output`，之後回空內容。
fn http_hook(output: Value) -> Value {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}/hook", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        let mut bodies = std::iter::once(output.to_string());
        for mut stream in listener.incoming().flatten() {
            let (mut seen, mut buf) = (Vec::new(), [0u8; 8192]);
            // 請求內容是 JSON 物件，收到結尾的 `}` 就讀完了。
            while let Ok(n @ 1..) = stream.read(&mut buf) {
                seen.extend_from_slice(&buf[..n]);
                if seen.ends_with(b"}") {
                    break;
                }
            }
            let body = bodies.next().unwrap_or_default();
            let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        }
    });
    json!({"type": "http", "url": url, "timeout": 20})
}

/// AC-004-11：HTTP hook 的結果與 command hook 相同。
#[test]
fn http_hooks_use_the_same_rules() {
    for (output, requests, stdout) in [(context("CTXA"), 2, "A1A2\n"), (with(end(), block()), 1, "")] {
        let mut lab = Lab::new(&[]);
        lab.hooks.push(http_hook(output.clone()));
        let got = lab.print(&[], &[]);
        assert_eq!((got.requests.len(), got.stdout.as_str()), (requests, stdout), "{output}：{}", got.stderr);
        assert_eq!(got.requests.last().unwrap().to_string().contains("CTXA"), requests == 2);
    }
}
