//! `ommd auth login|logout|status` 黑箱整合測試（REQ-221 第一階段 M0-M2）。
//!
//! 每個測試使用獨立的 HOME（tempdir），絕不碰觸使用者的真實憑證；金鑰值
//! 僅出現在 tempdir 內的憑證檔，絕不印到 stdout/stderr。

use assert_cmd::Command;
use serde_json::Value;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

fn ommd() -> Command {
    Command::cargo_bin("ommd").expect("ommd 二進位檔未建置")
}

/// 執行 `ommd auth status --json` 並解析回 JSON。
fn auth_status(home: &std::path::Path, envs: &[(&str, &str)]) -> Value {
    let mut cmd = ommd();
    cmd.env("HOME", home);
    // 清理可能干擾 activeProvider 的模型相關變數，使預設模型為 "moda"。
    cmd.env_remove("OMMD_MODEL");
    cmd.env_remove("ANTHROPIC_MODEL");
    // 清理會被當作認證來源的 auth token 舊／新名，使測試 hermetic（不受
    // 執行環境中殘留的 ANTHROPIC_AUTH_TOKEN 等污染）。
    cmd.env_remove("OMMD_AUTH_TOKEN");
    cmd.env_remove("ANTHROPIC_AUTH_TOKEN");
    cmd.env_remove("ANTHROPIC_API_KEY");
    cmd.env_remove("OMMD_API_KEY");
    cmd.env_remove("MODA_API_KEY");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.arg("auth").arg("status").arg("--json");
    let output = cmd.output().expect("spawn ommd auth status");
    assert!(
        output.status.success(),
        "auth status 失敗：{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect(&format!(
        "auth status 輸出非 JSON：{}",
        String::from_utf8_lossy(&output.stdout)
    ))
}

#[test]
fn status_without_any_key_is_not_logged_in() {
    // AC-221-02：沒有任何金鑰 → loggedIn:false、activeProvider:"moda"、
    // method:"none"、source:"none"，exit 0。
    let home = tempfile::tempdir().expect("建立臨時 HOME");
    let v = auth_status(home.path(), &[]);
    assert_eq!(v["loggedIn"], false);
    assert_eq!(v["activeProvider"], "moda");
    assert_eq!(v["method"], "none");
    assert_eq!(v["source"], "none");
    assert!(v["credentials"].as_array().unwrap().is_empty());
}

#[test]
fn status_with_env_api_key() {
    // AC-221-01：只設 OMMD_API_KEY、沒有憑證庫 → loggedIn:true、
    // activeProvider:"moda"、method:"api-key"、source:"env:OMMD_API_KEY"，exit 0。
    let home = tempfile::tempdir().expect("建立臨時 HOME");
    let v = auth_status(home.path(), &[("OMMD_API_KEY", "sk-env-test-key")]);
    assert_eq!(v["loggedIn"], true);
    assert_eq!(v["activeProvider"], "moda");
    assert_eq!(v["method"], "api-key");
    assert_eq!(v["source"], "env:OMMD_API_KEY");
}

#[test]
fn login_then_status_shows_credential_store() {
    // AC-221-03/06/07 的片段：非 TTY 登入寫入 0600 憑證檔；status 顯示
    // credential-store 且不洩漏金鑰值；登出後回到未登入且冪等。
    let home = tempfile::tempdir().expect("建立臨時 HOME");
    let cred_file = home.path().join(".ommd").join(".credentials.json");

    let mut cmd = ommd();
    cmd.env("HOME", home.path())
        .arg("auth")
        .arg("login")
        .arg("--provider")
        .arg("moda");
    cmd.write_stdin("sk-login-test-key\n");
    let output = cmd.output().expect("spawn ommd auth login");
    assert!(
        output.status.success(),
        "auth login 失敗：{}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(cred_file.is_file(), "憑證檔應被建立");
    // POSIX 權限位元僅 unix 可驗（Windows 不 chmod，D-040）。
    #[cfg(unix)]
    {
        let mode = std::fs::metadata(&cred_file)
            .expect("憑證檔應被建立")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "憑證檔權限應為 0600，實際 {mode:o}");
    }

    let v = auth_status(home.path(), &[]);
    assert_eq!(v["loggedIn"], true);
    assert_eq!(v["activeProvider"], "moda");
    assert_eq!(v["source"], "credential-store");
    assert_eq!(v["credentials"][0]["provider"], "moda");
    assert_eq!(v["credentials"][0]["method"], "api-key");
    let text = serde_json::to_string(&v).unwrap();
    assert!(
        !text.contains("sk-login-test-key"),
        "憑證值不得出現在 auth status 輸出：{text}"
    );

    // 登出兩次皆為 exit 0（冪等，FR-221-05）。
    for _ in 0..2 {
        let mut cmd = ommd();
        cmd.env("HOME", home.path()).arg("auth").arg("logout");
        let output = cmd.output().expect("spawn ommd auth logout");
        assert!(output.status.success());
    }
    let v = auth_status(home.path(), &[]);
    assert_eq!(v["loggedIn"], false);
    assert_eq!(v["source"], "none");
}

#[test]
fn login_cancel_does_not_write_credential_file() {
    // AC-064-05：登入取消（stdin EOF / 空輸入）時不寫入憑證檔，
    // 輸出明確錯誤並以非零退出碼結束。
    let home = tempfile::tempdir().expect("建立臨時 HOME");
    let cred_file = home.path().join(".ommd").join(".credentials.json");

    let mut cmd = ommd();
    cmd.env("HOME", home.path())
        .arg("auth")
        .arg("login")
        .arg("--provider")
        .arg("moda");
    cmd.write_stdin("\n"); // 空輸入 = 使用者取消
    let output = cmd.output().expect("spawn ommd auth login");

    assert!(
        !output.status.success(),
        "auth login 取消應失敗，實際成功：{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("登入取消") || stderr.contains("取消"),
        "應輸出明確取消錯誤：{stderr}"
    );
    assert!(
        !cred_file.exists(),
        "登入取消時不得寫入憑證檔：{:?}",
        cred_file
    );
}
