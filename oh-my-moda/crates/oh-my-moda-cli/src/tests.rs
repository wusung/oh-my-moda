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

fn d021_isolated_settings(file_content: &str, managed_content: &str) -> (std::path::PathBuf, std::path::PathBuf, Vec<(String, Option<String>)>) {
    let temp = std::env::temp_dir().join(format!("ommd-d021-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(temp.join("home")).unwrap();
    let settings_file = temp.join("settings.json");
    std::fs::write(&settings_file, file_content).unwrap();
    let managed_file = temp.join("managed-settings.json");
    std::fs::write(&managed_file, managed_content).unwrap();
    let keys = [
        "HOME", "OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE",
        "OMMD_MANAGED_SETTINGS_FILE", "OMD_MANAGED_SETTINGS_FILE",
        "OMMD_MODEL",
        "OMMD_DEFAULT_OPUS_MODEL", "OMMD_DEFAULT_SONNET_MODEL", "OMMD_DEFAULT_HAIKU_MODEL",
        "ANTHROPIC_MODEL", "ANTHROPIC_DEFAULT_OPUS_MODEL", "ANTHROPIC_DEFAULT_SONNET_MODEL", "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    ];
    let saved: Vec<(String, Option<String>)> = keys.iter().map(|k| (k.to_string(), std::env::var(k).ok())).collect();
    unsafe {
        std::env::set_var("HOME", temp.join("home"));
        std::env::set_var("OMMD_SETTINGS_FILE", &settings_file);
        std::env::remove_var("OMD_SETTINGS_FILE");
        std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed_file);
        std::env::remove_var("OMD_MANAGED_SETTINGS_FILE");
        std::env::remove_var("OMMD_MODEL");
        std::env::remove_var("OMMD_DEFAULT_OPUS_MODEL");
        std::env::remove_var("OMMD_DEFAULT_SONNET_MODEL");
        std::env::remove_var("OMMD_DEFAULT_HAIKU_MODEL");
        std::env::remove_var("ANTHROPIC_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_OPUS_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_SONNET_MODEL");
        std::env::remove_var("ANTHROPIC_DEFAULT_HAIKU_MODEL");
    }
    (temp, settings_file, saved)
}

fn d021_restore_env(saved: &[(String, Option<String>)]) {
    unsafe {
        for (k, v) in saved {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
    }
}

fn d021_policy_warnings(warnings: &[String]) -> Vec<String> {
    warnings.iter().filter(|w| w.contains("模型政策移除")).cloned().collect()
}

#[test]
fn d021_fallback_model_all_excluded_is_unset_single_warning() {
    // D-021 / FR-174-05 / FR-175-10：flag 存在但全部被模型政策剔除 → fallback_model = None，
    // 僅一條「模型政策移除」警告；flag parse-stage 空值 → 保留 settings 鏈。
    let (temp, _settings_file, saved) = d021_isolated_settings(
        r#"{"model": {"name": "primary-x"}, "fallbackModel": ["ok-b"]}"#,
        r#"{"deniedModels": ["fail-a", "fail-b"]}"#,
    );
    let _guard = scoped_guard(|| d021_restore_env(&saved));

    let (settings, warnings) = crate::setup::collect_startup_warnings(None, false, Some("fail-a,fail-b"), None);
    assert!(settings.fallback_model.is_none(), "全部被剔除應視為未設，實際: {:?}", settings.fallback_model);
    let hits = d021_policy_warnings(&warnings);
    assert_eq!(hits.len(), 1, "應僅單一政策警告，實際: {warnings:?}");

    let (settings2, warnings2) = crate::setup::collect_startup_warnings(None, false, Some(",, ,"), None);
    assert_eq!(
        settings2.fallback_model.as_deref(),
        Some(&["ok-b".to_string()][..]),
        "parse-stage 空值應保留 settings 鏈，實際: {:?}",
        settings2.fallback_model
    );
    assert_eq!(
        d021_policy_warnings(&warnings2).len(),
        0,
        "parse-stage 空值不得產生政策警告：{warnings2:?}"
    );
    let _ = std::fs::remove_dir_all(&temp);
}

fn scoped_guard<F>(mut f: F) -> impl Drop
where
    F: FnMut(),
{
    struct Guard<F: FnMut()>(F);
    impl<F: FnMut()> Drop for Guard<F> {
        fn drop(&mut self) {
            (self.0)();
        }
    }
    Guard(f)
}

/// SA-035：`--agent` / `--agents` 參數解析。
#[test]
fn agent_flags_parse() {
    let agents_json = r#"{"demo":{"name":"demo","description":"d","prompt":"p","tools":[]}}"#;
    let args = Args::parse_from(["ommd", "--agent", "demo", "--agents", agents_json]);
    assert_eq!(args.agent.as_deref(), Some("demo"));
    assert_eq!(args.agents.as_deref(), Some(agents_json));
    assert!(!args.agents_file);

    let args = Args::parse_from(["ommd", "--agents-file", "--agents", "/path/to/agents.json"]);
    assert!(args.agent.is_none());
    assert_eq!(args.agents.as_deref(), Some("/path/to/agents.json"));
    assert!(args.agents_file);

    let args = Args::parse_from(["ommd"]);
    assert!(args.agent.is_none());
    assert!(args.agents.is_none());
}
