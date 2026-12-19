use super::*;

/// REQ-066 / AC-066-01~06：`ommd mcp <子命令>` 必須被 clap 解析為頂級
/// `Commands::Mcp`，而不能被 `prompt` 位置參數（`num_args = 0..`）吞掉
/// 進而落入互動模式 fallback。
#[test]
fn mcp_list_is_top_level_subcommand_not_prompt() {
    let args = Args::parse_from(["ommd", "mcp", "list"]);
    assert!(
        matches!(args.command, Some(Commands::Mcp(McpCommands::List))),
        "mcp list 應解析為 Commands::Mcp(List)，實際 command={:?} prompt={:?}",
        args.command, args.prompt
    );
    assert!(args.prompt.is_empty(), "prompt 不應吞下 mcp 子命令：{:?}", args.prompt);
}

#[test]
fn mcp_add_is_routed_to_mcp_subcommand() {
    let args = Args::parse_from(["ommd", "mcp", "add", "test-stdio", "--", "node", "-v"]);
    assert!(
        matches!(args.command, Some(Commands::Mcp(McpCommands::Add { .. }))),
        "mcp add 應路由至 Mcp 子命令，實際 command={:?} prompt={:?}",
        args.command, args.prompt
    );
}

#[test]
fn mcp_add_transport_http_is_routed() {
    let args = Args::parse_from([
        "ommd",
        "mcp",
        "add",
        "--transport",
        "http",
        "sentry",
        "https://mcp.sentry.dev/mcp",
    ]);
    assert!(
        matches!(args.command, Some(Commands::Mcp(McpCommands::Add { .. }))),
        "mcp add --transport 應路由至 Mcp 子命令，實際 command={:?} prompt={:?}",
        args.command, args.prompt
    );
}

#[test]
fn mcp_add_json_is_routed() {
    let args = Args::parse_from([
        "ommd",
        "mcp",
        "add-json",
        "ws",
        "{\"type\":\"websocket\",\"url\":\"wss://example.invalid/mcp\"}",
    ]);
    assert!(
        matches!(args.command, Some(Commands::Mcp(McpCommands::AddJson { .. }))),
        "mcp add-json 應路由至 Mcp 子命令，實際 command={:?} prompt={:?}",
        args.command, args.prompt
    );
}

#[test]
fn mcp_login_no_browser_is_routed() {
    let args = Args::parse_from(["ommd", "mcp", "login", "--no-browser", "test-srv"]);
    assert!(
        matches!(args.command, Some(Commands::Mcp(McpCommands::Login { .. }))),
        "mcp login --no-browser 應路由至 Mcp 子命令，實際 command={:?} prompt={:?}",
        args.command, args.prompt
    );
}

#[test]
fn mcp_reset_project_choices_is_routed() {
    let args = Args::parse_from(["ommd", "mcp", "reset-project-choices"]);
    assert!(
        matches!(args.command, Some(Commands::Mcp(McpCommands::ResetProjectChoices))),
        "mcp reset-project-choices 應路由至 Mcp 子命令，實際 command={:?} prompt={:?}",
        args.command, args.prompt
    );
}

#[test]
fn mcp_get_and_remove_are_routed() {
    let args = Args::parse_from(["ommd", "mcp", "get", "sentry"]);
    assert!(
        matches!(args.command, Some(Commands::Mcp(McpCommands::Get { .. }))),
        "mcp get 應路由至 Mcp 子命令，實際 command={:?} prompt={:?}",
        args.command, args.prompt
    );
    let args = Args::parse_from(["ommd", "mcp", "remove", "sentry"]);
    assert!(
        matches!(args.command, Some(Commands::Mcp(McpCommands::Remove { .. }))),
        "mcp remove 應路由至 Mcp 子命令，實際 command={:?} prompt={:?}",
        args.command, args.prompt
    );
}

#[test]
fn bare_prompt_still_works() {
    // 單一 argv token 視為一個 prompt 值（不拆分空格）。
    let args = Args::parse_from(["ommd", "hello world"]);
    assert!(args.command.is_none());
    assert_eq!(args.prompt, vec!["hello world".to_string()]);

    // 多 token 互動式提示不得被誤解析為子命令。
    let args = Args::parse_from(["ommd", "say", "hello"]);
    assert!(args.command.is_none());
    assert_eq!(args.prompt, vec!["say".to_string(), "hello".to_string()]);
}

// REQ-103 / REQ-025: --cloud 接收 description、session ID、URL 三種形式
#[test]
fn cloud_description_parsed() {
    let args = Args::parse_from(["ommd", "--cloud", "test session"]);
    assert_eq!(args.cloud.as_deref(), Some("test session"));
}

#[test]
fn cloud_session_id_parsed() {
    let args = Args::parse_from([
        "ommd",
        "--cloud",
        "123e4567-e89b-12d3-a456-426655440000",
    ]);
    assert_eq!(
        args.cloud.as_deref(),
        Some("123e4567-e89b-12d3-a456-426655440000")
    );
}

#[test]
fn cloud_url_parsed() {
    let args = Args::parse_from(["ommd", "--cloud", "https://claude.ai/code/abc123"]);
    assert_eq!(args.cloud.as_deref(), Some("https://claude.ai/code/abc123"));
}

#[test]
fn cloud_url_http_parsed() {
    let args = Args::parse_from(["ommd", "--cloud", "http://example.local/session"]);
    assert_eq!(args.cloud.as_deref(), Some("http://example.local/session"));
}
