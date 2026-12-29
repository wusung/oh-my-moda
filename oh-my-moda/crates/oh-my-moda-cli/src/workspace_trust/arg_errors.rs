//! 只看命令列就能判定的錯誤（FR-293-02）：早於信任詢問，也早於讀取工作階段。

use crate::args::{validate_session_name, validate_worktree_name};
use crate::Args;
use oh_my_moda_agent::cli_session_store::SessionStore;

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("Error: {message}");
    std::process::exit(2);
}

/// 詢問信任之前呼叫：另含只有互動模式才會遇到的錯誤。
pub(super) fn exit_if_invalid(args: &Args) {
    if let Some(Some(name)) = &args.worktree
        && let Err(e) = validate_worktree_name(name)
    {
        eprintln!("Error: {e}");
        std::process::exit(1); // 與建立 worktree 時的結束碼相同
    }
    if args.disable_slash_commands && !args.background && args.remote_control.is_none() {
        slash_commands_disabled();
    }
    check_session_options(args);
}

/// 互動模式不能停用斜線命令。
pub(crate) fn slash_commands_disabled() -> ! {
    fail("slash commands are disabled")
}

/// 工作階段選項的格式與互斥。
pub(crate) fn check_session_options(args: &Args) {
    // NFR-056-02: validate --name before any session-store read/write.
    if let Some(Err(e)) = args.name.as_deref().map(validate_session_name) {
        fail(e);
    }
    if args.pr.is_some() && args.session_id.is_none() {
        fail("--pr requires --session-id <uuid>");
    }
    if let Some(raw) = args.session_id.as_deref().filter(|_| !args.no_session_persistence)
        && SessionStore::parse_id(raw).is_err()
    {
        fail(format!("--session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got '{raw}'"));
    }
    if !args.no_session_persistence && args.session_id.is_none() && args.continue_session && args.resume.is_some() {
        fail("--continue and --resume cannot be used together");
    }
    if args.cloud.is_some() {
        if args.no_session_persistence {
            fail("--cloud requires session persistence (--no-session-persistence is set)");
        }
        let conflicts = [
            (args.session_id.is_some(), "--session-id"),
            (args.continue_session, "--continue"),
            (args.resume.is_some(), "--resume"),
        ];
        if let Some((_, flag)) = conflicts.iter().find(|(given, _)| *given) {
            fail(format!("--cloud and {flag} cannot be used together"));
        }
    }
    if args.teleport.is_some() && args.no_session_persistence {
        fail("--teleport 需要會話持久化（未設 --no-session-persistence）");
    }
    check_from_pr(args);
}

/// REQ-040：`--from-pr` 的格式、與持久化及其他會話選項的互斥（結束碼 2）。
fn check_from_pr(args: &Args) {
    let Some(raw) = args.from_pr.as_deref() else { return };
    if SessionStore::normalize_pr(raw).is_err() {
        fail(format!("invalid PR identifier '{raw}' (expected a PR number like 123, or a URL like https://github.com/<owner>/<repo>/pull/123)"));
    }
    if args.no_session_persistence {
        fail("--from-pr requires session persistence (--no-session-persistence is set)");
    }
    let conflicts = [
        (args.resume.is_some(), "--resume"),
        (args.continue_session, "--continue"),
        (args.session_id.is_some(), "--session-id"),
        (args.cloud.is_some(), "--cloud"),
        (args.teleport.is_some(), "--teleport"),
    ];
    if let Some((_, flag)) = conflicts.iter().find(|(given, _)| *given) {
        fail(format!("--from-pr and {flag} cannot be used together"));
    }
}
