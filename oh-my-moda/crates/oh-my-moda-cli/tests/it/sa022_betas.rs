//! SA-022（REQ-022）：`--betas` 與 `OMMD_BETAS` → `anthropic-beta` 標頭。
//! 復用 sa332_custom_headers 的 support 與 header，不複製，也不改其測試。
#![cfg(target_os = "linux")]

use crate::sa332_custom_headers::{header, Sandbox, O, LEGACY_WARNING};
use crate::sa332_custom_headers as sa332;

/// 每次用新的沙盒執行（stub 的請求紀錄會累計）；結束碼必須是 0。
fn run(envs: &[(&str, &str)], args: &[&str]) -> (Vec<String>, String) {
    let start = Sandbox::ommd_endpoint().with("OMMD_API_KEY", O);
    let sb = envs.iter().fold(start, |sb, (key, value)| sb.with(key, value));
    let o = sb.run(args);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    (sb.stub.requests(), o.stderr)
}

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

/// 斷言沒有任何訊息請求帶 anthropic-beta（且至少有一個訊息請求）。
fn assert_no_beta(requests: &[String]) {
    assert_beta(requests, &[]);
}

#[test]
fn the_flag_adds_one_header() {
    let (requests, _) = run(&[], &["-p", "hi", "--betas", "example-beta"]);
    assert_beta(&requests, &["example-beta"]);

    let (requests, _) = run(&[], &["-p", "hi", "--betas", "b1,b2", "b3"]);
    assert_beta(&requests, &["b1,b2,b3"]);

    // 對照：沒有旗標 → 沒有這個標頭
    let (requests, _) = run(&[], &["-p", "hi"]);
    assert_no_beta(&requests);
}

#[test]
fn the_flag_and_the_variable_are_merged() {
    let (requests, _) =
        run(&[("OMMD_BETAS", "b2,b3")], &["-p", "hi", "--betas", "b1,b2"]);
    assert_beta(&requests, &["b1,b2,b3"]);
}

#[test]
fn the_legacy_name_is_a_fallback() {
    let (requests, stderr) = run(&[("ANTHROPIC_BETAS", "old")], &["-p", "hi"]);
    assert_beta(&requests, &["old"]);
    assert_eq!(sa332::count(&stderr, LEGACY_WARNING), 1, "{}", stderr);

    let (requests, stderr) = run(
        &[("ANTHROPIC_BETAS", "old"), ("OMMD_BETAS", "new")],
        &["-p", "hi"],
    );
    assert_beta(&requests, &["new"]);
    assert_eq!(sa332::count(&stderr, LEGACY_WARNING), 0, "{}", stderr);
}

#[test]
fn invalid_names_are_skipped_with_a_warning() {
    let (requests, stderr) = run(&[], &["-p", "hi", "--betas", "bad!!", "ok"]);
    assert_beta(&requests, &["ok"]);
    assert!(
        stderr.contains("ignoring invalid beta name 'bad!!'"),
        "{}",
        stderr
    );

    // 只有 bad!! → 結束碼 0、沒有標頭
    let (requests, _) = run(&[], &["-p", "hi", "--betas", "bad!!"]);
    assert_no_beta(&requests);
}

#[test]
fn subagents_send_it_and_other_requests_do_not() {
    let (requests, _) =
        run(&[], &["-p", crate::sa332_custom_headers::CALL_AGENT, "--betas", "b1"]);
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
    let (requests, _) = run(&[("OMMD_BETAS", "b1")], &["--list-models"]);
    assert!(
        requests.iter().any(|r| r.starts_with("GET ")),
        "沒有 GET 請求：{requests:?}"
    );
    assert!(
        requests.iter().all(|r| beta_values(r).is_empty()),
        "{requests:?}"
    );
}

#[test]
fn a_custom_header_wins() {
    let (requests, _) = run(
        &[("OMMD_CUSTOM_HEADERS", "anthropic-beta: custom")],
        &["-p", "hi", "--betas", "b1"],
    );
    assert_beta(&requests, &["custom"]);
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
    // 不帶 -p：訊息請求（若有）都不帶 anthropic-beta；允許沒有訊息請求
    assert!(
        messages(&sb.stub.requests())
            .iter()
            .all(|r| beta_values(r).is_empty()),
        "{:?}",
        sb.stub.requests()
    );

    // 改用 OMMD_BETAS → 沒有這個警告（新沙盒）；若有訊息請求，都帶 b1（/exit 可能直接結束，允許沒有訊息請求）
    let sb = Sandbox::ommd_endpoint()
        .with("OMMD_API_KEY", O)
        .with("OMMD_BETAS", "b1");
    let o = sb.run_with_stdin(&[], "hi\n/exit\n");
    assert!(!o.stderr.contains("--betas only applies with -p"), "{}", o.stderr);
    assert!(
        messages(&sb.stub.requests())
            .iter()
            .all(|r| beta_values(r) == vec!["b1".to_string()]),
        "{:?}",
        sb.stub.requests()
    );
}
