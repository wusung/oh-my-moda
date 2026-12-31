//! D-240（REQ-081 FR-081-08～10）：`modelPricing` 的 Claude Code 格式，在 `-p` 與 `ommd usage` 實際生效。
#![cfg(unix)]

use crate::d114_support::Run;
use crate::sa034_max_budget::{assert_cost, output, result, sandbox, say, TWO_USD};
use serde_json::{json, Value};

const JSON: &[&str] = &["-p", "go", "--output-format", "json"];
const MODEL: &str = "claude-sonnet-4-6";
const SESSION: &str = "5a178b17-8b17-4b17-8b17-000000000240";

/// output 100,000 tokens：list price 為 1.5 美元，這份設定為 12 × 0.1 × 0.85 ＝ 1.02 美元。
fn claude_code() -> Value {
    json!({"modelPricing": {"multiplier": 0.85, "overrides": {MODEL: {
        "input": 2.4, "output": 12, "cacheRead": 0.24, "cacheWrite5m": 3, "cacheWrite1h": 4.8}}}})
}

fn warnings(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|line| line.contains("modelPricing")).collect()
}

#[track_caller]
fn assert_basis(run: &Run, cost: f64, basis: &str) {
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let result = result(run);
    assert_cost(&result, cost);
    assert_eq!(result["modelUsage"][MODEL]["costBasis"], basis, "{result}");
}

/// 同一個會話的 `-p` 結果與 `ommd usage` 都採用設定的單價。
#[test]
fn print_mode_and_usage_agree() {
    let (mut sb, _requests) = sandbox(vec![say(output(TWO_USD))]);
    sb.env("OMMD_MODEL", MODEL);
    sb.write("managed.json", &claude_code().to_string());
    let run = sb.run(&[JSON, &["--session-id", SESSION]].concat());
    assert_basis(&run, 1.02, "managed");
    assert!(warnings(&run).is_empty(), "{}", run.stderr);
    let usage = sb.run(&["--session-id", SESSION, "usage"]);
    assert!(usage.stdout.contains("$1.0200 (at your organization's configured rates)"), "{}{}", usage.stdout, usage.stderr);
}

/// AC-081-12：有效的部分照用；每個問題在 stderr 警告一次，stdout 仍是單一 JSON。
#[test]
fn problems_are_reported_once() {
    let (mut sb, _requests) = sandbox(vec![say(output(TWO_USD))]);
    sb.env("OMMD_MODEL", MODEL);
    sb.write("managed.json", &json!({"modelPricing": {"multiplier": 0.5, "m": 0.8, "overides": {}}}).to_string());
    let expected = ["m", "overides"].map(|key| format!("ommd: warning: modelPricing.{key}：無法辨識，已忽略"));
    let run = sb.run(JSON);
    assert_basis(&run, 0.75, "managed");
    assert_eq!(warnings(&run), expected);
    serde_json::from_str::<Value>(&run.stdout).expect("stdout 只有 JSON");
    for args in [&["-p", "/usage"][..], &["usage"]] {
        let run = sb.run(args);
        assert_eq!(run.code, Some(0), "{args:?}：{}", run.stderr);
        assert_eq!(warnings(&run), expected, "{args:?}");
        assert!(!run.stdout.contains("modelPricing."), "{args:?}：{}", run.stdout);
    }
}

/// 只讀 managed 層。對照：同一份設定放在 managed 時生效。
#[test]
fn other_layers_have_no_effect() {
    let text = claude_code().to_string();
    for (file, args, cost, basis) in [
        ("managed.json", &[][..], 1.02, "managed"),
        ("home/.ommd/settings.json", &[], 1.5, "list"),
        ("proj/.claude/settings.json", &[], 1.5, "list"),
        ("unused.json", &["--settings", text.as_str()], 1.5, "list"),
    ] {
        let (mut sb, _requests) = sandbox(vec![say(output(TWO_USD))]);
        sb.env("OMMD_MODEL", MODEL);
        sb.trust(&["proj"]);
        std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
        sb.write(file, &text);
        assert_basis(&sb.run(&[JSON, args].concat()), cost, basis);
    }
}
