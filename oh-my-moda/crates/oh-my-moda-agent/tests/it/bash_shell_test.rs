// D-010 regression tests: BashTool executes commands through `sh -c`
// (Claude Code parity): shell metacharacters, quoting, variables and
// command substitution must all be handled by the shell, not by
// argument-splitting logic in the tool.
use oh_my_moda_agent::tool::{BashTool, Tool};
use serde_json::json;
use crate::tool;

async fn run_bash(command: &str) -> serde_json::Value {
    let tool = BashTool::new();
    tool.invoke(json!({ "command": command }))
        .await
        .expect("bash tool invocation failed")
}

#[tokio::test]
async fn test_shell_and_chain_pipe_redirect() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    let cmd = format!(
        "mkdir -p {0} && cd {0} && touch a.txt && echo OK | tee out.txt && cat out.txt",
        work.display()
    );
    let out = run_bash(&cmd).await;
    assert_eq!(out.get("status").and_then(|v| v.as_i64()), Some(0), "stderr: {}", out["stderr"]);
    let stdout = out.get("stdout").and_then(|v| v.as_str()).unwrap();
    assert!(stdout.contains("OK"), "stdout missing OK: {stdout}");
    assert!(work.join("a.txt").exists());
    assert_eq!(std::fs::read_to_string(work.join("out.txt")).unwrap().trim(), "OK");
}

#[tokio::test]
async fn test_shell_quoted_args_with_spaces() {
    let tmp = tempfile::tempdir().unwrap();
    let target = tmp.path().join("a b");
    let cmd = format!("mkdir -p \"{}\"", target.display());
    let out = run_bash(&cmd).await;
    assert_eq!(out.get("status").and_then(|v| v.as_i64()), Some(0), "stderr: {}", out["stderr"]);
    assert!(target.is_dir(), "expected single directory with space: {:?}", target);
}

#[tokio::test]
async fn test_shell_variable_and_arithmetic_expansion() {
    let out = run_bash("echo $HOME | wc -c").await;
    assert_eq!(out.get("status").and_then(|v| v.as_i64()), Some(0));
    let n: i64 = out["stdout"].as_str().unwrap().trim().parse().unwrap();
    assert!(n > 1, "expected $HOME byte count > 1, got {n}");

    let out = run_bash("echo $((1+1))").await;
    assert_eq!(out["stdout"].as_str().unwrap().trim(), "2");
}

#[tokio::test]
async fn test_shell_command_substitution() {
    let out = run_bash("echo $(echo d010-subst)").await;
    assert_eq!(out.get("status").and_then(|v| v.as_i64()), Some(0));
    assert_eq!(out["stdout"].as_str().unwrap().trim(), "d010-subst");
}

#[tokio::test]
async fn test_shell_or_and_semicolon() {
    let out = run_bash("false || echo fallback").await;
    assert_eq!(out["stdout"].as_str().unwrap().trim(), "fallback");

    let out = run_bash("echo first; echo second").await;
    let stdout = out["stdout"].as_str().unwrap();
    assert!(stdout.lines().any(|l| l == "first"));
    assert!(stdout.lines().any(|l| l == "second"));
}

#[tokio::test]
async fn test_shell_redirect_and_stderr_merge() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("redirect.txt");
    let cmd = format!("echo redirected > {} 2>&1", file.display());
    let out = run_bash(&cmd).await;
    assert_eq!(out.get("status").and_then(|v| v.as_i64()), Some(0), "stderr: {}", out["stderr"]);
    assert_eq!(std::fs::read_to_string(&file).unwrap().trim(), "redirected");
}

#[tokio::test]
async fn test_shell_pipe_line_count() {
    let out = run_bash("printf 'a\\nb\\n' | wc -l").await;
    assert_eq!(out.get("status").and_then(|v| v.as_i64()), Some(0));
    assert_eq!(out["stdout"].as_str().unwrap().trim(), "2");
}

#[tokio::test]
async fn test_shell_empty_command_rejected() {
    let tool = BashTool::new();
    let result = tool.invoke(json!({ "command": "   " })).await;
    assert!(result.is_err());
}
