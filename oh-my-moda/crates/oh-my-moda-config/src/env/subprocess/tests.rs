use super::*;
use std::ffi::OsStr;

#[test]
fn removes_only_the_listed_variables() {
    let mut cmd = Command::new("true");
    remove_inherited_credentials(&mut cmd);
    let mut removed: Vec<_> = cmd.get_envs().map(|(k, v)| (k.to_owned(), v.is_none())).collect();
    let mut expected: Vec<_> = SENSITIVE_ENV_VARS.iter().map(|k| (OsStr::new(k).to_owned(), true)).collect();
    removed.sort();
    expected.sort();
    assert_eq!(removed, expected);
}

#[test]
fn value_set_after_removal_is_kept() {
    let mut cmd = Command::new("true");
    remove_inherited_credentials(&mut cmd);
    cmd.env("ANTHROPIC_API_KEY", "explicit");
    let value = cmd.get_envs().find(|(k, _)| *k == "ANTHROPIC_API_KEY").and_then(|(_, v)| v);
    assert_eq!(value, Some(OsStr::new("explicit")));
}

#[test]
fn sensitive_command_removes_sensitive_env_vars() {
    for var in SENSITIVE_ENV_VARS {
        std::env::set_var(var, "fake-value");
    }
    let cmd = super::sensitive_command("true");
    for var in SENSITIVE_ENV_VARS {
        assert!(
            cmd.get_envs().all(|(k, _)| k != var),
            "{var} should be removed by sensitive_command",
        );
    }
    // HOME 應從設定檔取得（D-145 行為保留）
    if let Some(home) = crate::settings_env::settings_home() {
        assert_eq!(
            cmd.get_envs().find(|(k, _)| k == "HOME").and_then(|(_, v)| v),
            Some(OsStr::new(home))
        );
    }
}

#[test]
fn sensitive_tokio_command_removes_sensitive_env_vars() {
    for var in SENSITIVE_ENV_VARS {
        std::env::set_var(var, "fake-value");
    }
    let cmd = super::sensitive_tokio_command("true");
    let std_cmd = cmd.as_std_mut();
    for var in SENSITIVE_ENV_VARS {
        assert!(
            std_cmd.get_envs().all(|(k, _)| k != var),
            "{var} should be removed by sensitive_tokio_command",
        );
    }
}

#[test]
fn ommd_self_command_keeps_sensitive_env_vars() {
    for var in SENSITIVE_ENV_VARS {
        std::env::set_var(var, "fake-value");
    }
    let cmd = super::ommd_self_command("true");
    for var in SENSITIVE_ENV_VARS {
        assert!(
            cmd.get_envs().any(|(k, _)| k == var),
            "{var} should be kept by ommd_self_command",
        );
    }
}
