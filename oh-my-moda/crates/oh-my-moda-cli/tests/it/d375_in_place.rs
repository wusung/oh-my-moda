//! D-375：主機端改寫憑證庫後，執行中的沙箱命令仍讀不到它。
//!
//! HOME、工作目錄在暫存目錄下，金鑰是假的。`bwrap` 無法使用時印出 `SKIPPED（未驗證）`；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, wait_for, Env};
use serde_json::json;
use std::io::Write;
use std::process::{Command, Stdio};

fn sandbox_available() -> bool {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    let reason = match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => return true,
        Ok(out) => String::from_utf8_lossy(&out.stderr).trim().to_string(),
        Err(e) => e.to_string(),
    };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）d375：{reason}");
    false
}

/// 命令啟動後，另一個行程以假金鑰登入（改寫憑證庫）；同一命令仍讀不到憑證庫。
/// 對照：同一命令讀得到 HOME 內的一般檔案，且憑證庫確實寫入了新金鑰。
#[test]
fn a_rewritten_credential_store_stays_hidden() {
    if !sandbox_available() {
        return;
    }
    let env = Env::new().setting("sandbox", json!({"enabled": true})).var("OMMD_TRUST_WORKSPACE", "1");
    let store = env.at("home/.ommd/.credentials.json");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    std::fs::write(&store, r#"{"version":1,"credentials":[]}"#).unwrap();
    std::fs::write(env.at("home/plain.txt"), "PLAIN").unwrap();
    let command = "touch ready; for i in $(seq 600); do [ -f go ] && break; sleep 0.05; done; \
                   cat $HOME/.ommd/.credentials.json $HOME/plain.txt > seen 2>&1; true";
    let mut running = env.spawn(&["-p", "go"], move |turn, _| (turn == 0).then(|| bash(command)));
    wait_for("沙箱命令啟動", || env.at("work/ready").exists().then_some(()));

    let mut login = env.command(&["auth", "login", "--provider", "moda", "--method", "api-key"], 9);
    let mut login = login.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    login.stdin.take().unwrap().write_all(b"FAKE-NEW-KEY\n").unwrap();
    assert!(login.wait().unwrap().success());
    assert!(std::fs::read_to_string(&store).unwrap().contains("FAKE-NEW-KEY"));

    std::fs::write(env.at("work/go"), "").unwrap();
    assert!(running.wait().success());
    let seen = std::fs::read_to_string(env.at("work/seen")).unwrap();
    assert!(seen.contains("PLAIN") && !seen.contains("FAKE-NEW-KEY") && !seen.contains(r#""credentials""#), "{seen}");
}
