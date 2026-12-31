//! SA-332（REQ-303 AC-303-01～04、06、07）：模型請求的自訂標頭。隔離 HOME、假金鑰、本機 stub。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
pub(crate) mod support;

use serde_json::json;
pub(crate) use support::{CALL_AGENT, LEGACY_WARNING, O, SUB_PROMPT, Sandbox, Stub, count};

const NEW: &str = "OMMD_CUSTOM_HEADERS";
const OLD: &str = "ANTHROPIC_CUSTOM_HEADERS";

fn sandbox(variable: &str, lines: &[&str]) -> Sandbox {
    let newline = char::from(10).to_string();
    Sandbox::ommd_endpoint().with("OMMD_API_KEY", O).with(variable, &lines.join(&newline))
}

/// 請求中 `name` 標頭的所有值。
pub(crate) fn header(request: &str, name: &str) -> Vec<String> {
    let head = request.lines().skip(1).take_while(|l| !l.is_empty());
    let pairs = head.filter_map(|l| l.split_once(':'));
    pairs.filter(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim().to_string()).collect()
}

/// 每條送往模型端點的路徑都有自訂標頭，而且沒有重複。
#[test]
fn every_model_request_carries_the_headers() {
    let lines = [
        "X-One: 1", "X-Two: a: b", "no colon", "", " x-one : 2 ",
        "authorization: Bearer Z", "x-api-key: K", "Host: evil", "Content-Length: 3",
    ];
    let cases: [&[&str]; 5] = [
        &["-p", "hi"],
        &["--list-models"],
        &["--model", "other", "-p", "hi"],
        &["--file", "file_abc:out.txt", "-p", "hi"],
        &["agent-prompt", "general-purpose", "hi"],
    ];
    for args in cases {
        let sb = sandbox(NEW, &lines);
        let o = sb.run(args);
        assert_eq!(o.code, Some(0), "{args:?}: {}", o.stderr);
        let requests = sb.stub.requests();
        assert!(!requests.is_empty(), "{args:?}");
        for r in &requests {
            assert_eq!(header(r, "x-one"), ["2"], "{r}");
            assert_eq!(header(r, "x-two"), ["a: b"], "{r}");
            assert_eq!(header(r, "host"), ["evil"], "{r}");
            assert_eq!(header(r, "x-api-key"), ["K"], "{r}");
            assert_eq!(header(r, "authorization").len(), 1, "{r}");
            assert!(header(r, "content-length").iter().all(|v| v != "3"), "{r}");
        }
        for r in requests.iter().filter(|r| r.starts_with("POST ")) {
            // Messages 以 `x-api-key` 送憑證；OpenAI 相容端點以 `Authorization` 送憑證，不被取代。
            let own = r.contains("/chat/completions");
            let expected = if own { format!("Bearer {O}") } else { "Bearer Z".to_string() };
            assert_eq!(header(r, "authorization"), [expected], "{r}");
        }
    }
}

/// AC-303-04：子代理的請求也帶標頭；HTTP MCP 伺服器收不到。
#[test]
fn subagents_get_the_headers_and_mcp_servers_do_not() {
    let sb = sandbox(NEW, &["X-Tag: SECRETVAL"]);
    let other = Stub::start(sb.path("unused.env"));
    sb.write("mcp.json", &json!({"mcpServers": {"t": {"type": "http", "url": format!("{}/mcp", other.url())}}}));
    let mcp = sb.path("mcp.json");
    let o = sb.run(&["--mcp-config", mcp.to_str().unwrap(), "-p", CALL_AGENT]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    let requests = sb.stub.requests();
    assert!(requests.iter().any(|r| r.contains(SUB_PROMPT) && !r.contains(CALL_AGENT)), "子代理沒有送出請求");
    assert!(requests.iter().all(|r| header(r, "x-tag") == ["SECRETVAL"]), "{requests:?}");
    assert!(other.hits() > 0, "MCP 伺服器沒有收到請求：{}", o.stderr);
    assert!(other.requests().iter().all(|r| header(r, "x-tag").is_empty()), "{:?}", other.requests());
}

/// 寫在使用者設定檔 `env` 的值同樣生效。
#[test]
fn user_settings_env_is_used() {
    let sb = sandbox("UNRELATED", &["x"]);
    sb.claude_env(json!({NEW: "X-Tag: from-settings"}));
    let o = sb.run(&["-p", "hi"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(sb.stub.hits() > 0 && sb.stub.requests().iter().all(|r| header(r, "x-tag") == ["from-settings"]));
}

/// AC-303-03：沒有請求，exit 1，訊息不含名稱與值。
#[test]
fn invalid_headers_stop_before_any_request() {
    for (line, part) in [("X-Bad: “secretval", "value"), ("X Bad: secretval", "name")] {
        let sb = sandbox(NEW, &["X-One: 1", line]);
        let o = sb.run(&["-p", "hi"]);
        assert_eq!(o.code, Some(1), "{}", o.stderr);
        assert_eq!(sb.stub.hits(), 0);
        assert!(o.stderr.contains(&format!("invalid {NEW}: the {part} of header 2 of 2")), "{}", o.stderr);
        let all = format!("{}{}", o.stdout, o.stderr).to_lowercase();
        assert!(!all.contains("secretval") && !all.contains("x-bad") && !all.contains("x bad"), "{all}");
    }
}

/// AC-303-07：舊名有效並警告一次；同時設定時用新名。
#[test]
fn legacy_name_is_a_fallback() {
    let sb = sandbox(OLD, &["X-Tag: old"]);
    let o = sb.run(&["-p", "hi"]);
    assert!(sb.stub.requests().iter().all(|r| header(r, "x-tag") == ["old"]) && sb.stub.hits() > 0);
    assert_eq!(count(&o.stderr, LEGACY_WARNING), 1, "{}", o.stderr);

    let sb = sandbox(OLD, &["X-Tag: old"]).with(NEW, "X-Tag: new");
    let o = sb.run(&["-p", "hi"]);
    assert!(sb.stub.requests().iter().all(|r| header(r, "x-tag") == ["new"]) && sb.stub.hits() > 0);
    assert_eq!(count(&o.stderr, LEGACY_WARNING), 0, "{}", o.stderr);
}

/// AC-303-06：值不出現在輸出、除錯記錄與會話檔；沒有冒號的行只記行號。
#[test]
fn values_are_never_printed() {
    let sb = sandbox(NEW, &["X-Tag: SECRETVAL", "SECRETLINE"]);
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(sb.stub.requests().iter().all(|r| header(r, "x-tag") == ["SECRETVAL"]) && sb.stub.hits() > 0);
    sb.assert_not_printed("SECRETVAL", &o);
    sb.assert_not_printed("SECRETLINE", &o);
    let log = std::fs::read_to_string(sb.path("debug.log")).unwrap();
    assert!(log.contains("OMMD_CUSTOM_HEADERS: line 2 ignored"), "{log}");
}
