//! SA-199：會話目錄（含檔案快照清單）在沙箱內不可寫，即使 `allowWrite` 列出 `~/.moda`。
#![cfg(target_os = "linux")]

use crate::sa314_support::{Env, bash};
use serde_json::json;
use std::io::Write;
use std::process::Command;

/// `bwrap` 無法使用時印出 `SKIPPED`；設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
fn bwrap_available() -> bool {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    if Command::new("bwrap").args(PROBE).output().is_ok_and(|out| out.status.success()) {
        return true;
    }
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "bwrap 無法使用");
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）sa199_sandbox：bwrap 無法使用");
    false
}

/// T34：寫 `sessions/` 失敗，寫 `~/.moda` 其他位置成功；目錄原本不存在時佔位是目錄，之後仍能存會話。
#[test]
fn sessions_stay_read_only_when_moda_is_writable() {
    if !bwrap_available() {
        return;
    }
    let env = Env::new().setting("sandbox", json!({"enabled": true, "filesystem": {"allowWrite": ["~/.moda"]}}));
    std::fs::create_dir_all(env.at("home/.moda")).unwrap();
    let sessions = env.at("home/.moda/sessions");
    let env = env.var("OMMD_SESSIONS_DIR", sessions.to_str().unwrap());
    // 直接寫在命令列的路徑會先被文字檢查擋下，所以放進腳本。
    std::fs::write(env.at("probe"), "test -d \"$HOME/.moda/sessions\" && echo DIR; touch \"$HOME/.moda/sessions/x\"").unwrap();
    std::fs::write(env.at("other"), "touch \"$HOME/.moda/other\"").unwrap();
    let steps = |turn: usize| [bash("sh ../probe"), bash("sh ../other")].get(turn).cloned();

    let run = env.print_with(&["--no-session-persistence"], move |turn, _| steps(turn));
    let (text, is_error) = run.result(0);
    assert!(is_error && text.contains("DIR"), "{text}");
    assert!(!run.result(1).1, "{:?}", run.result(1));
    assert!(env.at("home/.moda/other").exists() && !sessions.join("x").exists());
    assert!(!sessions.is_file(), "佔位不得是檔案");

    let run = env.print_with(&[], move |turn, _| steps(turn));
    assert!(run.result(0).1, "{:?}", run.result(0));
    let saved = std::fs::read_dir(&sessions).unwrap().count();
    assert!(saved > 0 && !sessions.join("x").exists(), "ommd 仍能存會話");
}
