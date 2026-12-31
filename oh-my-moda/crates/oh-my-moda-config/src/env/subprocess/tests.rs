use super::*;
use std::ffi::OsStr;

#[test]
fn removes_only_the_listed_variables() {
    let mut cmd = Command::new("true");
    remove_keys(&mut cmd, &BTreeSet::from(["ACME_KEY".to_string()]));
    let mut removed: Vec<_> = cmd.get_envs().map(|(k, v)| (k.to_owned(), v.is_none())).collect();
    let names = SENSITIVE_ENV_VARS.iter().chain(&["ACME_KEY"]);
    let mut expected: Vec<_> = names.map(|k| (OsStr::new(k).to_owned(), true)).collect();
    removed.sort();
    expected.sort();
    assert_eq!(removed, expected);
}

#[test]
fn value_set_after_removal_is_kept() {
    let mut cmd = Command::new("true");
    remove_inherited_credentials(&mut cmd);
    cmd.env("ANTHROPIC_API_KEY", "explicit");
    let value = cmd.get_envs().find(|(k, _)| *k == OsStr::new("ANTHROPIC_API_KEY")).and_then(|(_, v)| v);
    assert_eq!(value, Some(OsStr::new("explicit")));
}

#[test]
fn sensitive_command_removes_sensitive_env_vars() {
    let cmd = super::sensitive_command("true");
    for var in SENSITIVE_ENV_VARS {
        assert!(
            cmd.get_envs().any(|(k, v)| k == OsStr::new(var) && v.is_none()),
            "{var} should be removed",
        );
    }
    // HOME 應從設定檔取得（D-145 行為保留）
    if let Some(home) = crate::settings_env::settings_home() {
        assert_eq!(
            cmd.get_envs().find(|(k, _)| *k == OsStr::new("HOME")).and_then(|(_, v)| v),
            Some(OsStr::new(home))
        );
    }
}

#[test]
fn sensitive_tokio_command_removes_sensitive_env_vars() {
    let mut cmd = super::sensitive_tokio_command("true");
    let std_cmd = cmd.as_std_mut();
    for var in SENSITIVE_ENV_VARS {
        assert!(
            std_cmd.get_envs().any(|(k, v)| k == OsStr::new(var) && v.is_none()),
            "{var} should be removed",
        );
    }
}

#[test]
fn ommd_self_command_keeps_sensitive_env_vars() {
    let cmd = super::ommd_self_command("true");
    for var in SENSITIVE_ENV_VARS {
        // ommd_self_command 不移除，變數不應出現在 get_envs()（未繼承時不會列出）。
        assert!(
            cmd.get_envs().all(|(k, _)| k != OsStr::new(var)),
            "{var} should be inherited"
        );
    }
}

/// D-368：`remove_inherited_credentials_and_custom_headers` 移除自訂標頭與金鑰，
/// 但保留其他變數（照 CC 只在內部 git／gh 使用）。
#[test]
fn d368_remove_inherited_credentials_and_custom_headers() {
    let mut cmd = Command::new("true");
    for var in [
        "OMMD_CUSTOM_HEADERS",
        "ANTHROPIC_CUSTOM_HEADERS",
        "ANTHROPIC_API_KEY",
        "KEPT_VAR",
    ] {
        cmd.env(var, "x");
    }
    super::remove_inherited_credentials_and_custom_headers(&mut cmd);
    let envs: Vec<_> = cmd
        .get_envs()
        .map(|(k, v)| (k.to_string_lossy().into_owned(), v.is_none()))
        .collect();
    for var in ["OMMD_CUSTOM_HEADERS", "ANTHROPIC_CUSTOM_HEADERS", "ANTHROPIC_API_KEY"] {
        assert!(
            envs.iter().any(|(n, removed)| n == var && *removed),
            "{var} should be removed: {envs:?}"
        );
    }
    assert!(
        envs.iter().any(|(n, removed)| n == "KEPT_VAR" && !*removed),
        "KEPT_VAR should remain: {envs:?}"
    );
}

/// D-368：`remove_custom_headers` 只移除自訂標頭，不動金鑰（內部 gh／glab 用）。
#[test]
fn d368_remove_custom_headers_only() {
    let mut cmd = Command::new("true");
    cmd.env("OMMD_CUSTOM_HEADERS", "x: 1");
    cmd.env("ANTHROPIC_CUSTOM_HEADERS", "y: 2");
    cmd.env("ANTHROPIC_API_KEY", "sk-secret");
    super::remove_custom_headers(&mut cmd);
    let envs: Vec<_> = cmd
        .get_envs()
        .map(|(k, v)| (k.to_string_lossy().into_owned(), v.is_none()))
        .collect();
    assert!(
        envs.iter().any(|(n, removed)| n == "OMMD_CUSTOM_HEADERS" && *removed),
        "OMMD_CUSTOM_HEADERS should be removed: {envs:?}"
    );
    assert!(
        envs.iter().any(|(n, removed)| n == "ANTHROPIC_CUSTOM_HEADERS" && *removed),
        "ANTHROPIC_CUSTOM_HEADERS should be removed: {envs:?}"
    );
    assert!(
        envs.iter().any(|(n, removed)| n == "ANTHROPIC_API_KEY" && !*removed),
        "ANTHROPIC_API_KEY should remain: {envs:?}"
    );
}

/// D-368：Bash／hook／stdio MCP 照 CC 保留自訂標頭（`sensitive_command` 不移除它們）。
#[test]
fn d368_sensitive_command_keeps_custom_headers() {
    let mut cmd = Command::new("true");
    cmd.env("OMMD_CUSTOM_HEADERS", "x: 1");
    cmd.env("ANTHROPIC_API_KEY", "sk-secret");
    super::remove_inherited_credentials(&mut cmd); // sensitive_command 底層行為
    let envs: Vec<_> = cmd
        .get_envs()
        .map(|(k, v)| (k.to_string_lossy().into_owned(), v.is_none()))
        .collect();
    assert!(
        envs.iter().any(|(n, removed)| n == "OMMD_CUSTOM_HEADERS" && !*removed),
        "OMMD_CUSTOM_HEADERS should be kept by sensitive_command: {envs:?}"
    );
    assert!(
        envs.iter().any(|(n, removed)| n == "ANTHROPIC_API_KEY" && *removed),
        "ANTHROPIC_API_KEY should be removed by sensitive_command: {envs:?}"
    );
}

/// D-368：`internal_git_command()` 建立的是 git 命令。
#[test]
fn d368_internal_git_command_is_git() {
    let cmd = super::internal_git_command();
    assert_eq!(cmd.get_program(), OsStr::new("git"));
}
