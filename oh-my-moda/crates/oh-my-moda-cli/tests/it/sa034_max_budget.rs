//! SA-034（REQ-034）：`-p --max-budget-usd` 與 `-p` 的花費估算。
//! 隔離 HOME、假金鑰；stub 依序回覆並回報指定的用量。模型 `moda` 沒有單價，output 每 1M 為 20 美元。
#![cfg(unix)]

use crate::d114_support::pty::{Pty, ENTER};
use crate::d114_support::{Run, Sandbox, READY};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 這個 output 用量花費 2 美元。
pub const TWO_USD: u64 = 100_000;
const TEXT: &str = "SA034-MODEL-TEXT";

pub type Requests = Arc<Mutex<Vec<String>>>;

pub fn output(tokens: u64) -> Value {
    json!({"input_tokens": 0, "output_tokens": tokens})
}

pub fn say(usage: Value) -> Value {
    json!({"content": [{"type": "text", "text": TEXT}], "stop_reason": "end_turn", "usage": usage})
}

fn call(id: &str, name: &str, input: Value, usage: Value) -> Value {
    json!({"content": [{"type": "tool_use", "id": id, "name": name, "input": input}], "stop_reason": "tool_use", "usage": usage})
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n @ 1..) = stream.read(&mut tmp) {
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf);
        let Some((head, body)) = text.split_once("\r\n\r\n") else { continue };
        let head = head.to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok()).unwrap_or(0);
        if body.len() >= len {
            return text.into_owned();
        }
    }
    String::new()
}

/// 依序回覆 POST；用完後重複最後一則。回傳收到的 POST。
fn stub(sb: &mut Sandbox, replies: Vec<Value>) -> Requests {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    sb.env("OMMD_BASE_URL", &format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port()));
    let requests = Requests::default();
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let request = read_request(&mut stream);
            let (status, body) = if request.starts_with("POST ") {
                let mut seen = seen.lock().unwrap();
                let mut reply = replies[seen.len().min(replies.len() - 1)].clone();
                seen.push(request);
                reply["id"] = json!("msg");
                reply["type"] = json!("message");
                reply["role"] = json!("assistant");
                reply["model"] = json!("stub");
                ("200 OK", reply.to_string())
            } else {
                ("404 Not Found", "{}".to_string())
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    requests
}

pub fn sandbox(replies: Vec<Value>) -> (Sandbox, Requests) {
    let mut sb = Sandbox::new();
    let requests = stub(&mut sb, replies);
    (sb, requests)
}

fn count(requests: &Requests) -> usize {
    requests.lock().unwrap().len()
}

#[track_caller]
pub fn result(r: &Run) -> Value {
    let last = r.stdout.lines().last().unwrap_or_else(|| panic!("沒有輸出：{}", r.stderr));
    serde_json::from_str(last).unwrap_or_else(|e| panic!("{e}：{}", r.stdout))
}

#[track_caller]
pub fn assert_cost(result: &Value, expected: f64) {
    let cost = result["total_cost_usd"].as_f64().unwrap();
    assert!((cost - expected).abs() < 1e-9, "預期 {expected}：{result}");
}

#[track_caller]
fn assert_exceeded(r: &Run, amount: &str, cost: f64) {
    assert_eq!(r.code, Some(1), "{}{}", r.stdout, r.stderr);
    let result = result(r);
    assert_eq!(result["subtype"], "error_max_budget_usd", "{result}");
    assert_eq!(result["is_error"], true, "{result}");
    assert_eq!(result["errors"], json!([format!("Reached maximum budget (${amount})")]), "{result}");
    assert_eq!(result["terminal_reason"], "budget_exhausted", "{result}");
    assert!(result.get("result").is_none(), "{result}");
    assert!(result["session_id"].is_string() && result["usage"].is_object(), "{result}");
    assert_cost(&result, cost);
}

/// AC-034-06：無效值不送出請求；對照組為有效值。
#[test]
fn invalid_amount_is_rejected_before_any_request() {
    let (sb, requests) = sandbox(vec![say(output(1))]);
    for value in ["0", "-1", "abc", "", "inf", "NaN"] {
        let r = sb.run(&["-p", "go", "--max-budget-usd", value]);
        assert_eq!(r.code, Some(1), "{value:?}：{}", r.stderr);
        let line = format!("error: option '--max-budget-usd <amount>' argument '{value}' is invalid. --max-budget-usd must be a number greater than 0");
        assert!(r.stderr.lines().any(|l| l == line), "{value:?}：{}", r.stderr);
        assert_eq!(count(&requests), 0, "{value:?}");
    }
    let r = sb.run(&["-p", "go", "--max-budget-usd", "1.5"]);
    assert_eq!((r.code, count(&requests)), (Some(0), 1), "{}", r.stderr);
}

/// AC-034-01、09：低於上限與沒有上限時正常結束，並回報花費。
#[test]
fn below_the_limit_and_without_a_limit_succeed() {
    for limit in [&["--max-budget-usd", "1000"][..], &[]] {
        let (sb, _requests) = sandbox(vec![say(output(TWO_USD))]);
        let r = sb.run(&[&["-p", "go", "--output-format", "json"], limit].concat());
        assert_eq!(r.code, Some(0), "{}", r.stderr);
        let result = result(&r);
        assert_eq!((&result["subtype"], &result["result"]), (&json!("success"), &json!(TEXT)), "{result}");
        assert!(result.get("terminal_reason").is_none(), "{result}");
        assert_cost(&result, 2.0);
        assert_eq!(result["modelUsage"], json!({"moda": {"costUSD": 2.0, "costBasis": "unknown"}}), "{result}");
    }
}

/// AC-034-02、03：三種輸出格式。金額照使用者輸入的字串。
#[test]
fn reaching_the_limit_reports_the_budget_error() {
    let (sb, requests) = sandbox(vec![say(output(TWO_USD))]);
    let r = sb.run(&["-p", "go", "--max-budget-usd", "0.010"]);
    assert_eq!((r.code, r.stdout.as_str()), (Some(1), "Error: Exceeded USD budget (0.010)"), "{}", r.stderr);
    assert!(!r.stderr.contains(TEXT), "{}", r.stderr);
    for format in ["json", "stream-json"] {
        let r = sb.run(&["-p", "go", "--max-budget-usd", "0.010", "--output-format", format]);
        assert_exceeded(&r, "0.010", 2.0);
        assert_eq!(r.stdout.contains(TEXT), format == "stream-json", "回覆只出現在 assistant 事件：{}", r.stdout);
        assert_eq!(result(&r)["num_turns"], 1);
    }
    assert_eq!(count(&requests), 3);
}

/// AC-034-04：達到上限的回應要求的工具不執行；對照組為足夠的上限。之後仍可接回會話。
#[test]
fn tool_calls_of_the_last_response_do_not_run() {
    for (limit, runs) in [("0.01", false), ("1000", true)] {
        let mut sb = Sandbox::new();
        let probe = sb.path("probe.txt");
        let bash = call("toolu_probe", "bash", json!({"command": format!("touch '{}'", probe.display())}), output(TWO_USD));
        let requests = stub(&mut sb, vec![bash, say(output(1))]);
        let args = ["-p", "go", "--allowedTools", "Bash", "--output-format", "stream-json", "--verbose", "--max-budget-usd", limit];
        let r = sb.run(&args);
        assert_eq!(probe.exists(), runs, "{limit}：{}{}", r.stdout, r.stderr);
        assert_eq!(r.stdout.contains("tool_result"), runs, "{limit}：{}", r.stdout);
        assert_eq!(count(&requests), if runs { 2 } else { 1 }, "{limit}");
        if runs {
            assert_eq!(r.code, Some(0), "{}", r.stderr);
            continue;
        }
        assert_exceeded(&r, "0.01", 2.0);
        assert!(r.stdout.contains("toolu_probe"), "assistant 事件仍要輸出：{}", r.stdout);
        let r = sb.run(&["-p", "next", "--continue"]);
        assert_eq!(r.code, Some(0), "{}{}", r.stdout, r.stderr);
        let resumed = requests.lock().unwrap().last().unwrap().clone();
        assert!(resumed.contains("toolu_probe") && resumed.contains("reached its --max-budget-usd limit"), "{resumed}");
    }
}

/// AC-034-05：累計達到上限才停止。
#[test]
fn spend_accumulates_across_turns() {
    let step = |n: u32| call(&format!("toolu_{n}"), "bash", json!({"command": format!("true {n}")}), output(TWO_USD * 3 / 10));
    let (sb, requests) = sandbox(vec![step(1), step(2), step(3), say(output(1))]);
    let r = sb.run(&["-p", "go", "--allowedTools", "Bash", "--output-format", "json", "--max-budget-usd", "1"]);
    assert_exceeded(&r, "1", 1.2);
    assert_eq!((count(&requests), &result(&r)["num_turns"]), (2, &json!(2)));
}

/// AC-034-10：快取讀取與兩種快取寫入也計入，`usage` 照端點回報。
#[test]
fn cache_tokens_are_priced() {
    let cache = |read: u64, five: u64, hour: u64| {
        json!({"input_tokens": 0, "output_tokens": 0, "cache_read_input_tokens": read, "cache_creation_input_tokens": five + hour,
            "cache_creation": {"ephemeral_5m_input_tokens": five, "ephemeral_1h_input_tokens": hour}})
    };
    const M: u64 = 1_000_000;
    for (usage, expected) in [(cache(M, 0, 0), 0.20), (cache(0, M, 0), 5.0), (cache(0, 0, M), 8.0)] {
        let (sb, _requests) = sandbox(vec![say(usage.clone())]);
        let result = result(&sb.run(&["-p", "go", "--output-format", "json"]));
        assert_cost(&result, expected);
        for key in ["cache_read_input_tokens", "cache_creation_input_tokens"] {
            assert_eq!(result["usage"][key], usage[key], "{result}");
        }
    }
}

/// AC-034-11：`modelPricing` 優先於內建價格表。
#[test]
fn price_source_is_reported() {
    let managed = json!({"modelPricing": {"claude-opus-4-5": {"input": 1, "output": 10}}}).to_string();
    for (settings, cost, basis) in [(managed.as_str(), 1.0, "managed"), ("{}", 2.5, "list")] {
        let (mut sb, _requests) = sandbox(vec![say(output(TWO_USD))]);
        sb.env("OMMD_MODEL", "claude-opus-4-5");
        sb.write("managed.json", settings);
        let result = result(&sb.run(&["-p", "go", "--output-format", "json"]));
        assert_cost(&result, cost);
        assert_eq!(result["modelUsage"], json!({"claude-opus-4-5": {"costUSD": cost, "costBasis": basis}}), "{result}");
    }
}

/// AC-034-12：前景子代理達到上限時整個執行結束；對照組為足夠的上限。
#[test]
fn subagent_spend_stops_the_whole_run() {
    for (limit, runs) in [("1", false), ("1000", true)] {
        let mut sb = Sandbox::new();
        let probe = sb.path("probe.txt");
        let agent = json!({"subagent_type": "general-purpose", "description": "probe", "prompt": "SA034-SUBAGENT"});
        let replies = vec![
            call("toolu_agent", "Agent", agent, output(1000)),
            call("toolu_probe", "bash", json!({"command": format!("touch '{}'", probe.display())}), output(TWO_USD)),
            say(output(0)),
        ];
        let requests = stub(&mut sb, replies);
        let args = ["-p", "go", "--permission-mode", "bypassPermissions", "--output-format", "json", "--max-budget-usd", limit];
        let r = sb.run(&args);
        assert_eq!(probe.exists(), runs, "{limit}：{}{}", r.stdout, r.stderr);
        assert!(requests.lock().unwrap()[1].contains("SA034-SUBAGENT"), "第二個請求應來自子代理");
        if runs {
            assert_eq!((r.code, count(&requests)), (Some(0), 4), "{}{}", r.stdout, r.stderr);
            assert_cost(&result(&r), 2.02);
        } else {
            assert_eq!(count(&requests), 2, "{}", r.stdout);
            assert_exceeded(&r, "1", 2.02);
        }
    }
}

/// AC-034-08：互動模式接受旗標，但不限制花費，也不提示。
#[test]
fn interactive_mode_ignores_the_limit() {
    let (sb, requests) = sandbox(vec![say(output(TWO_USD))]);
    sb.trust(&["proj"]);
    let mut pty = Pty::start(&sb, &["--max-budget-usd", "0.01"]);
    pty.wait_text(READY);
    for turn in 1..=2 {
        pty.send(b"go");
        pty.send(ENTER);
        pty.wait_until("回覆", |screen| screen.matches(TEXT).count() >= turn);
    }
    assert!(count(&requests) >= 2);
    let screen = pty.text();
    assert!(!screen.contains("budget"), "{screen}");
}

const JSON: [&str; 4] = ["-p", "go", "--output-format", "json"];

/// AC-034-14：接回會話時累計先前的花費，但上限只看本次執行；分支沿用，新會話從零開始。
#[test]
fn resumed_sessions_add_earlier_spend_to_the_total_only() {
    let (sb, _requests) = sandbox(vec![say(output(TWO_USD))]);
    let run = |extra: &[&str]| sb.run(&[&JSON[..], extra].concat());
    let cost = |r: &Run, expected: f64| {
        assert_eq!(r.code, Some(0), "{}{}", r.stdout, r.stderr);
        let result = result(r);
        assert_eq!(result["subtype"], "success", "{result}");
        assert_cost(&result, expected);
        assert_eq!(result["modelUsage"]["moda"]["costUSD"], result["total_cost_usd"], "{result}");
        assert_eq!(result["usage"]["output_tokens"], TWO_USD, "`usage` 只含本次執行：{result}");
        result["session_id"].as_str().unwrap().to_string()
    };
    let id = cost(&run(&["--max-budget-usd", "3"]), 2.0);
    for total in [4.0, 6.0] {
        assert_eq!(cost(&run(&["--max-budget-usd", "3", "--continue"]), total), id);
    }
    assert_exceeded(&run(&["--max-budget-usd", "1", "--resume", &id]), "1", 8.0);
    assert_ne!(cost(&run(&["--resume", &id, "--fork-session"]), 10.0), id);
    assert_ne!(cost(&run(&[]), 2.0), id);
    assert_eq!(cost(&run(&["--resume", &id]), 10.0), id, "分支的花費不影響原會話");
}

/// 子代理與互動模式的花費也留在會話中。
#[test]
fn earlier_spend_includes_subagents_and_interactive_turns() {
    let agent = json!({"subagent_type": "general-purpose", "description": "probe", "prompt": "SA034-SUBAGENT"});
    let (sb, requests) = sandbox(vec![call("toolu_agent", "Agent", agent, output(1000)), say(output(TWO_USD)), say(output(0))]);
    let r = sb.run(&[&JSON[..], &["--permission-mode", "bypassPermissions"]].concat());
    assert_eq!((r.code, count(&requests)), (Some(0), 3), "{}{}", r.stdout, r.stderr);
    assert_cost(&result(&r), 2.02);
    assert_cost(&result(&sb.run(&[&JSON[..], &["--continue"]].concat())), 2.02);

    let (sb, _requests) = sandbox(vec![say(output(TWO_USD))]);
    sb.trust(&["proj"]);
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_text(READY);
    pty.send(b"go");
    pty.send(ENTER);
    pty.wait_until("回覆", |screen| screen.contains(TEXT));
    drop(pty);
    let r = sb.run(&[&JSON[..], &["--continue"]].concat());
    assert_eq!(r.code, Some(0), "{}{}", r.stdout, r.stderr);
    let total = result(&r)["total_cost_usd"].as_f64().unwrap();
    assert!(total >= 4.0 - 1e-9, "互動模式的回合應計入：{total}");
}
