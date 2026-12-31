//! SA-022（REQ-022）：`--betas` 與 `OMMD_BETAS` → `anthropic-beta` 標頭。
//! 復用 sa332_custom_headers 的 support 與 header，不複製，也不改其測試。
#![cfg(target_os = "linux")]

use crate::sa332_custom_headers::{header, Sandbox, O, LEGACY_WARNING};
use crate::sa332_custom_headers as sa332;

/// 送往模型端點的訊息請求（以 `POST ` 開頭且路徑含 `/v1/messages`）。
fn messages(requests: &[String]) -> Vec<&str> {
    requests
        .iter()
        .filter(|r| r.starts_with("POST ") && r.contains("/v1/messages"))
        .map(|r| r.as_str())
        .collect()
}

/// `anthropic-beta` 標頭的所有值。
fn beta_values(request: &str) -> Vec<String> {
    header(request, "anthropic-beta")
}

/// 斷言每個訊息請求都恰好帶 expected 的 anthropic-beta，且至少有一個訊息請求。
fn assert_beta(requests: &[String], expected: &[&str]) {
    let msgs = messages(requests);
    assert!(!msgs.is_empty(), "沒有訊息請求：{requests:?}");
    for r in &msgs {
        assert_eq!(beta_values(r), expected, "{r}");
    }
}

/// 斷言沒有任何訊息請求帶 anthropic-beta。
fn assert_no_beta(requests: &[String]) {
    for r in messages(requests) {
        assert!(beta_values(r).is_empty(), "{r} 不該有 anthropic-beta");
    }
}

#[test]
fn the_flag_adds_one_header() {
    let sb = Sandbox::ommd_endpoint().with("OMMD_API_KEY", O);
    let o = sb.run(&["-p", "hi", "--betas", "example-beta"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_beta(&sb.stub.requests(), &["example-beta"]);

    let o = sb.run(&["-p", "hi", "--betas", "b1,b2", "b3"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_beta(&sb.stub.requests(), &["b1,b2,b3"]);

    // 對照：沒有旗標 → 沒有這個標頭
    let o = sb.run(&["-p", "hi"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_no_beta(&sb.stub.requests());
}

#[test]
fn the_flag_and_the_variable_are_merged() {
    let sb = Sandbox::ommd_endpoint()
        .with("OMMD_API_KEY", O)
        .with("OMMD_BETAS", "b2,b3");
    let o = sb.run(&["-p", "hi", "--betas", "b1,b2"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_beta(&sb.stub.requests(), &["b1,b2,b3"]);
}

#[test]
fn the_legacy_name_is_a_fallback() {
    let sb = Sandbox::ommd_endpoint()
        .with("OMMD_API_KEY", O)
        .with("ANTHROPIC_BETAS", "old");
    let o = sb.run(&["-p", "hi"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_beta(&sb.stub.requests(), &["old"]);
    assert_eq!(sa332::count(&o.stderr, LEGACY_WARNING), 1, "{}", o.stderr);

    let sb = Sandbox::ommd_endpoint()
        .with("OMMD_API_KEY", O)
        .with("ANTHROPIC_BETAS", "old")
        .with("OMMD_BETAS", "new");
    let o = sb.run(&["-p", "hi"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_beta(&sb.stub.requests(), &["new"]);
    assert_eq!(sa332::count(&o.stderr, LEGACY_WARNING), 0, "{}", o.stderr);
}

#[test]
fn invalid_names_are_skipped_with_a_warning() {
    let sb = Sandbox::ommd_endpoint().with("OMMD_API_KEY", O);
    let o = sb.run(&["-p", "hi", "--betas", "bad!!", "ok"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_beta(&sb.stub.requests(), &["ok"]);
    assert!(
        o.stderr.contains("ignoring invalid beta name 'bad!!'"),
        "{}",
        o.stderr
    );

    // 只有 bad!! → 結束碼 0、沒有標頭
    let o = sb.run(&["-p", "hi", "--betas", "bad!!"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_no_beta(&sb.stub.requests());
}

#[test]
fn subagents_send_it_and_other_requests_do_not() {
    let sb = Sandbox::ommd_endpoint().with("OMMD_API_KEY", O);
    let o = sb.run(&["-p", crate::sa332_custom_headers::CALL_AGENT, "--betas", "b1"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    let requests = sb.stub.requests();
    assert!(
        requests
            .iter()
            .any(|r| r.contains(crate::sa332_custom_headers::SUB_PROMPT)
                && !r.contains(crate::sa332_custom_headers::CALL_AGENT)),
        "子代理沒有送出請求：{requests:?}"
    );
    for r in messages(&requests) {
        assert_eq!(beta_values(r), &["b1"], "{r}");
    }

    // --list-models 加 OMMD_BETAS → 至少 1 個 GET，都沒有標頭
    let sb = Sandbox::ommd_endpoint()
        .with("OMMD_API_KEY", O)
        .with("OMMD_BETAS", "b1");
    let o = sb.run(&["--list-models"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    let requests = sb.stub.requests();
    assert!(
        requests.iter().any(|r| r.starts_with("GET ")),
        "沒有 GET 請求：{requests:?}"
    );
    assert_no_beta(&requests);
}

#[test]
fn a_custom_header_wins() {
    let sb = Sandbox::ommd_endpoint()
        .with("OMMD_API_KEY", O)
        .with("OMMD_CUSTOM_HEADERS", "anthropic-beta: custom");
    let o = sb.run(&["-p", "hi", "--betas", "b1"]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_beta(&sb.stub.requests(), &["custom"]);
}

#[test]
fn without_print_the_flag_is_ignored() {
    let sb = Sandbox::ommd_endpoint().with("OMMD_API_KEY", O);
    let o = sb.run_with_stdin(&["--betas", "b1"], "hi\n/exit\n");
    assert!(
        o.stderr.contains("--betas only applies with -p"),
        "{}",
        o.stderr
    );
    assert_no_beta(&sb.stub.requests());

    // 改用 OMMD_BETAS → 有標頭、沒有這個警告
    let sb = Sandbox::ommd_endpoint()
        .with("OMMD_API_KEY", O)
        .with("OMMD_BETAS", "b1");
    let o = sb.run_with_stdin(&[], "hi\n/exit\n");
    assert!(!o.stderr.contains("--betas only applies with -p"), "{}", o.stderr);
    assert_beta(&sb.stub.requests(), &["b1"]);
}
