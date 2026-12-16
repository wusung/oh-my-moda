use super::*;
use crate::args::Commands;
use crate::commands::mcp::McpCommands;

// 驗收 SA-086 退回根因驗證：`ommd mcp <子命令>` 必須被 clap 解析為頂級 `mcp`
// 子命令群，而不能被位置參數 `prompt`（num_args = 0..）當成互動提示吞掉。
#[test]
fn mcp_subcommand_not_swallowed_by_positional_prompt() {
    let cases: &[&[&str]] = &[
        &["ommd", "mcp", "add", "test-stdio", "--", "node", "-v"],
        &["ommd", "mcp", "add", "--transport", "http", "sentry", "https://mcp.sentry.dev/mcp"],
        &["ommd", "mcp", "list"],
        &["ommd", "mcp", "get", "sentry"],
        &["ommd", "mcp", "remove", "sentry"],
        &[
            "ommd",
            "mcp",
            "add-json",
            "ws",
            r#"{"type":"websocket","url":"wss://example.invalid/mcp"}"#,
        ],
        &["ommd", "mcp", "add-json", "piped", "-"],
        &["ommd", "mcp", "login", "--no-browser", "test-srv"],
        &["ommd", "mcp", "logout", "test-srv"],
        &["ommd", "mcp", "reset-project-choices"],
        &["ommd", "mcp", "serve"],
    ];
    for argv in cases {
        let args = Args::parse_from(argv.iter().copied());
        assert!(
            args.command.is_some(),
            "expected Some(command) for {:?}, got None; positional prompt={:?}",
            argv,
            args.prompt
        );
        assert!(
            args.prompt.is_empty(),
            "positional prompt swallowed mcp subcommand for {:?}: prompt={:?}",
            argv,
            args.prompt
        );
    }
}

#[test]
fn mcp_add_stdio_parses_args() {
    let args = Args::parse_from(["ommd", "mcp", "add", "test-stdio", "--", "node", "-v"]);
    let cmd = args.command.expect("mcp subcommand should parse");
    assert!(args.prompt.is_empty());
    match cmd {
        Commands::Mcp(mcp_cmd) => match mcp_cmd {
            McpCommands::Add {
            name,
            command_or_url,
            args: extra,
            transport,
            ..
        } => {
            assert_eq!(name, "test-stdio");
            assert_eq!(command_or_url, "node");
            assert_eq!(extra, vec!["-v"]);
            assert_eq!(transport, "stdio");
        }
        other => panic!("expected McpCommands::Add, got {:?}", other),
        },
        _ => panic!("expected Commands::Mcp, got {:?}", cmd),
    }
}

#[test]
fn resolve_remote_session_name_explicit_name_wins() {
    assert_eq!(
        resolve_remote_session_name(Some("myname"), Some("x"), Some("p-"), "SUFFIX"),
        "myname"
    );
}

#[test]
fn resolve_remote_session_name_falls_back_to_args_name() {
    // `--remote-control` without value => "default"; --name takes over.
    assert_eq!(
        resolve_remote_session_name(Some("default"), Some("x"), Some("p-"), "SUFFIX"),
        "x"
    );
}

#[test]
fn resolve_remote_session_name_uses_prefix_and_suffix() {
    assert_eq!(
        resolve_remote_session_name(Some("default"), None, Some("test-"), "1700000000-abcd1234"),
        "test-1700000000-abcd1234"
    );
}

#[test]
fn resolve_remote_session_name_defaults() {
    assert_eq!(resolve_remote_session_name(Some("default"), None, None, ""), "default");
    assert_eq!(resolve_remote_session_name(None, None, None, ""), "default");
}

#[test]
fn validate_session_name_rejects_empty_and_whitespace() {
    assert!(validate_session_name("").is_err());
    assert!(validate_session_name("   ").is_err());
    assert!(validate_session_name("\t\n").is_err());
}

#[test]
fn validate_session_name_length_boundary() {
    let ok_300 = "a".repeat(300);
    let too_long = "a".repeat(301);
    assert!(validate_session_name(&ok_300).is_ok());
    let err = validate_session_name(&too_long).unwrap_err();
    assert!(err.contains("301"), "error should contain actual length: {}", err);
    assert!(err.contains("300"), "error should contain the limit: {}", err);
    // Multibyte chars count as chars, not bytes.
    let ok_mb = "字".repeat(300);
    let too_long_mb = "字".repeat(301);
    assert!(validate_session_name(&ok_mb).is_ok());
    assert!(validate_session_name(&too_long_mb).is_err());
}
