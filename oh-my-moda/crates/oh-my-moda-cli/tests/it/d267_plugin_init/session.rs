//! AC-063-04、18：`init` 的產物在下一個會話可用，也能以 `plugin install` 安裝。

use super::{init, DEMO};
use super::harness::Sandbox;
#[path = "stub.rs"]
mod stub;

/// 送給模型的技能清單中，名稱含 `demo` 的列。
fn listed(s: &Sandbox) -> Vec<String> {
    let (url, requests) = stub::start();
    s.ommd_with(&["-p", "go"], &[("OMMD_BASE_URL", &url), ("NO_PROXY", "127.0.0.1")]).code(0);
    let requests = requests.lock().unwrap();
    let request = requests.first().expect("沒有送出請求");
    let system = request["system"].as_str().or_else(|| request["messages"][0]["content"].as_str()).unwrap();
    system.lines().filter(|l| l.starts_with("- ") && l.contains("demo")).map(str::to_string).collect()
}

#[test]
fn next_session_lists_the_skill_once() {
    let s = Sandbox::new();
    init(&s, &["demo", "--description", "D267 what: it does"]).code(0);
    assert_eq!(listed(&s), ["- demo: D267 what: it does"]);
}

#[test]
fn result_can_be_installed() {
    let s = Sandbox::new();
    init(&s, &["demo", "--directory", "out"]).code(0);
    s.ommd(&["plugin", "install", &s.path("proj/out/demo")]).code(0);
    let list = s.ommd(&["plugin", "list"]).code(0).stdout;
    assert!(list.contains("- demo ") && list.contains("[enabled]"), "{list}");
    assert_eq!(listed(&s).len(), 1);

    let s = Sandbox::new();
    init(&s, &["demo"]).code(0);
    s.ommd(&["plugin", "install", &s.path(DEMO)]).code(0);
}
