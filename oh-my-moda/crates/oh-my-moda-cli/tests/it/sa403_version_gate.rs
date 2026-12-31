//! SA-403（REQ-340 FR-340-03～05）：managed 設定限制可啟動的 ommd 版本。
#![cfg(unix)]

use serde_json::{Value, json};
use std::process::{Command, Output, Stdio};

const REFUSED: &str = "ommd 沒有啟動";
const TOO_HIGH: &str = "999.0.0";
/// 低於任何版本。
const TOO_LOW: &str = "0.0.0-0";

struct Sandbox(tempfile::TempDir);

impl Sandbox {
    fn new(managed: Value) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("home/.claude")).unwrap();
        std::fs::write(dir.path().join("managed.json"), managed.to_string()).unwrap();
        Self(dir)
    }

    fn run(&self, args: &[&str]) -> Output {
        let home = self.0.path().join("home");
        Command::new(env!("CARGO_BIN_EXE_ommd"))
            .args(args)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &home)
            .env("OMMD_MANAGED_SETTINGS_FILE", self.0.path().join("managed.json"))
            .env("OMMD_INSTALL_ENDPOINT", "http://127.0.0.1:9")
            .env("OMMD_BASE_URL", "http://127.0.0.1:9")
            .current_dir(&home)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn current() -> String {
    let out = Sandbox::new(json!({})).run(&["--version"]);
    String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap().to_string()
}

/// AC-340-03、04：版本不符時不啟動，說明指出上下限、目前版本與處理方式。
#[test]
fn versions_outside_the_range_do_not_start() {
    let current = current();
    for (key, limit, advice) in
        [("requiredMinimumVersion", TOO_HIGH, "ommd update"), ("requiredMaximumVersion", TOO_LOW, "安裝核准的版本")]
    {
        let sb = Sandbox::new(json!({key: limit}));
        for args in [&["-p", "hi"][..], &["mcp", "list"][..], &["--bg", "hi"][..], &[][..]] {
            let out = sb.run(args);
            let err = stderr(&out);
            assert_eq!(out.status.code(), Some(1), "{key} {args:?}: {err}");
            assert!(out.stdout.is_empty(), "{key} {args:?}: {out:?}");
            for part in [REFUSED, limit, current.as_str(), "組織核准的方式", advice] {
                assert!(err.contains(part), "{key} {args:?} 缺 {part}：{err}");
            }
        }
        assert!(sb.run(&["--version"]).status.success(), "{key}: --version 照常");
    }
}

/// AC-340-03、04：版本不符時，`doctor`、`update`、`install` 仍可執行。
#[test]
fn recovery_commands_keep_working() {
    let sb = Sandbox::new(json!({"requiredMinimumVersion": TOO_HIGH, "requiredMaximumVersion": TOO_LOW}));
    assert!(stderr(&sb.run(&["mcp", "list"])).contains(REFUSED), "對照：其他指令不啟動");
    let doctor = sb.run(&["doctor"]);
    assert!(!doctor.stdout.is_empty() && !stderr(&doctor).contains(REFUSED), "{doctor:?}");
    for (args, own_message) in [(&["update"][..], "ommd update"), (&["install"][..], "ommd install:")] {
        let err = stderr(&sb.run(args));
        assert!(err.contains(own_message) && !err.contains(REFUSED), "{args:?}: {err}");
    }
}

/// AC-340-05：無效的值忽略；等於上下限時允許；使用者設定的同名鍵不生效，也不警告。
#[test]
fn invalid_equal_and_user_level_limits_do_not_block() {
    let current = current();
    for limit in [json!("abc"), json!(5), json!(current)] {
        let sb = Sandbox::new(json!({"requiredMinimumVersion": limit, "requiredMaximumVersion": limit}));
        let out = sb.run(&["mcp", "list"]);
        assert!(out.status.success(), "{limit}: {out:?}");
    }
    let sb = Sandbox::new(json!({}));
    let user = json!({"requiredMinimumVersion": TOO_HIGH, "requiredMaximumVersion": TOO_LOW});
    std::fs::write(sb.0.path().join("home/.claude/settings.json"), user.to_string()).unwrap();
    let out = sb.run(&["mcp", "list"]);
    assert!(out.status.success() && !stderr(&out).contains("Version"), "{out:?}");
}
