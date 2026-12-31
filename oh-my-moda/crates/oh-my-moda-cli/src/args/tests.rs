use super::*;
use std::path::PathBuf;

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

/// D-087：`-s user` 與 `--scope user` 對 `mcp add`／`add-json`／`remove`／
/// `add-from-claude-desktop` 解析出相同的 scope（CLI 解析等價）。
#[test]
fn mcp_scope_short_and_long_are_equivalent() {
    let short = |args: &[&str]| Args::parse_from(args).command;

    let eq_add = |a: &[&str], b: &[&str]| {
        if let (
            Some(Commands::Mcp(McpCommands::Add { scope: s1, .. })),
            Some(Commands::Mcp(McpCommands::Add { scope: s2, .. })),
        ) = (short(a), short(b))
        {
            assert_eq!(s1, s2, "add -s/--scope 不一致");
        } else {
            panic!("add route mismatch: {:?} vs {:?}", short(a), short(b));
        }
    };
    eq_add(
        &["ommd", "mcp", "add", "n", "c", "-s", "user"],
        &["ommd", "mcp", "add", "n", "c", "--scope", "user"],
    );

    let eq_add_json = |a: &[&str], b: &[&str]| {
        if let (
            Some(Commands::Mcp(McpCommands::AddJson { scope: s1, .. })),
            Some(Commands::Mcp(McpCommands::AddJson { scope: s2, .. })),
        ) = (short(a), short(b))
        {
            assert_eq!(s1, s2, "add-json -s/--scope 不一致");
        } else {
            panic!("add-json route mismatch: {:?} vs {:?}", short(a), short(b));
        }
    };
    eq_add_json(
        &["ommd", "mcp", "add-json", "n", "{}", "-s", "user"],
        &["ommd", "mcp", "add-json", "n", "{}", "--scope", "user"],
    );

    let eq_remove = |a: &[&str], b: &[&str]| {
        if let (
            Some(Commands::Mcp(McpCommands::Remove { scope: s1, .. })),
            Some(Commands::Mcp(McpCommands::Remove { scope: s2, .. })),
        ) = (short(a), short(b))
        {
            assert_eq!(s1, s2, "remove -s/--scope 不一致");
        } else {
            panic!("remove route mismatch: {:?} vs {:?}", short(a), short(b));
        }
    };
    eq_remove(
        &["ommd", "mcp", "remove", "n", "-s", "user"],
        &["ommd", "mcp", "remove", "n", "--scope", "user"],
    );

    if let (
        Some(Commands::Mcp(McpCommands::AddFromClaudeDesktop { scope: s1 })),
        Some(Commands::Mcp(McpCommands::AddFromClaudeDesktop { scope: s2 })),
    ) = (
        short(&["ommd", "mcp", "add-from-claude-desktop", "-s", "user"]),
        short(&["ommd", "mcp", "add-from-claude-desktop", "--scope", "user"]),
    ) {
        assert_eq!(s1, s2, "add-from-claude-desktop -s/--scope 不一致");
    } else {
        panic!("add-from-claude-desktop route mismatch");
    }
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

// FR-030-01／02：--system-prompt[-file] 與 --append-system-prompt[-file] 的 load/check 行為。
#[test]
fn system_prompt_file_empty_replaces_with_empty_string() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sys.txt");
    std::fs::write(&path, "").unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.system_prompt_file = Some(path.clone());
    assert!(crate::args::system_prompt_files::check(&args, dir.path()).is_ok());
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.system_prompt, Some(String::new()));
}

#[test]
fn system_prompt_file_empty_with_text_keeps_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sys.txt");
    std::fs::write(&path, "").unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.system_prompt_file = Some(path.clone());
    args.system_prompt = Some("R".to_string());
    assert!(crate::args::system_prompt_files::check(&args, dir.path()).is_ok());
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.system_prompt, Some("R".to_string()));
}

#[test]
fn append_system_prompt_file_empty_keeps_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.txt");
    std::fs::write(&path, "").unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.append_system_prompt_file = Some(path.clone());
    assert!(crate::args::system_prompt_files::check(&args, dir.path()).is_ok());
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.append_system_prompt, None);
}

#[test]
fn system_prompt_file_with_text_and_flag() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sys.txt");
    std::fs::write(&path, "FILE").unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.system_prompt_file = Some(path.clone());
    args.system_prompt = Some("X".to_string());
    assert!(crate::args::system_prompt_files::check(&args, dir.path()).is_ok());
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.system_prompt, Some("FILE\n\nX".to_string()));
}

#[test]
fn system_prompt_file_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.system_prompt_file = Some(PathBuf::from("nonexistent.txt"));
    let err = crate::args::system_prompt_files::check(&args, dir.path()).unwrap_err();
    assert_eq!(err, "System prompt file not found: nonexistent.txt");
}

#[test]
fn system_prompt_file_is_directory_load_error() {
    let dir = tempfile::tempdir().unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.system_prompt_file = Some(dir.path().to_path_buf());
    assert!(crate::args::system_prompt_files::check(&args, dir.path()).is_ok());
    let err = crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap_err();
    assert!(err.starts_with("System prompt file not found:"));
}

// FR-030-01／02：沒有給任何旗標時不改變既有值。
#[test]
fn system_prompt_no_flags_load_keeps_none() {
    let dir = tempfile::tempdir().unwrap();
    let mut args = Args::parse_from(["ommd"]);
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.system_prompt, None);
    assert_eq!(args.append_system_prompt, None);
}

#[test]
fn append_system_prompt_only_load_keeps_system_none() {
    let dir = tempfile::tempdir().unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.append_system_prompt = Some("A".to_string());
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.system_prompt, None);
    assert_eq!(args.append_system_prompt, Some("A".to_string()));
}

#[test]
fn system_prompt_file_only_keeps_trailing_newline() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sys.txt");
    std::fs::write(&path, "FILE\n").unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.system_prompt_file = Some(path.clone());
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.system_prompt, Some("FILE\n".to_string()));
}

#[test]
fn append_system_prompt_file_only_keeps_trailing_newline() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.txt");
    std::fs::write(&path, "FILE\n").unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.append_system_prompt_file = Some(path.clone());
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.append_system_prompt, Some("FILE\n".to_string()));
}

#[test]
fn system_prompt_file_with_text_and_flag_trailing_newline() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sys.txt");
    std::fs::write(&path, "FILE\n").unwrap();
    let mut args = Args::parse_from(["ommd"]);
    args.system_prompt_file = Some(path.clone());
    args.system_prompt = Some("X".to_string());
    crate::args::system_prompt_files::load(&mut args, dir.path()).unwrap();
    assert_eq!(args.system_prompt, Some("FILE\n\nX".to_string()));
}
