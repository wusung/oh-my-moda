//! D-225（REQ-320 FR-320-01～07、10）：Bash 工具以 bash 執行的端對端測試。
//!
//! 隔離 HOME、127.0.0.1 模型 stub 與假金鑰。`SHLVL` 一律明確設定，否則 bash 可能自行載入 `~/.bashrc`。
//! 沒有 bash 時的行為見 `oh-my-moda-agent/tests/d225_without_bash.rs`；沙箱見 `sa093_sandbox_fs.rs`。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Run};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use crate::sa314_support;

const BASH: &str = "/bin/bash";
const ARRAY: &str = "[[ a == a ]] && arr=(1 2) && echo ${#arr[@]}";
/// 結尾的 `:` 讓 shell 不以 `readlink` 取代自己。
const EXE: &str = "readlink /proc/$$/exe; :";

fn env() -> Env {
    Env::new().var("SHLVL", "1")
}

fn run(env: &Env, commands: &[&str]) -> Run {
    env.print(&[], commands.iter().map(|c| bash(c)).collect())
}

fn stdout(run: &Run, i: usize) -> String {
    run.exec(i).stdout.trim_end().to_string()
}

/// 可執行的腳本，放在工作目錄以外。
fn program(env: &Env, name: &str, script: &str) -> PathBuf {
    let file = env.at("home").join(name);
    std::fs::write(&file, script).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    file
}

fn real(path: &str) -> String {
    std::fs::canonicalize(path).unwrap().display().to_string()
}

/// `sh -c` 實際執行的檔案。
fn system_sh() -> String {
    let out = Command::new("sh").arg("-c").arg(EXE).output().unwrap();
    String::from_utf8(out.stdout).unwrap().trim_end().to_string()
}

fn warnings(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| l.contains("CLAUDE_CODE_SHELL") || l.contains("OMMD_SHELL")).collect()
}

#[test]
fn ac01_every_login_shell_gets_bash() {
    for shell in [Some(BASH), Some("/usr/bin/fish"), Some("/bin/sh"), None] {
        let env = match shell {
            Some(shell) => env().var("SHELL", shell),
            None => env(),
        };
        let done = run(&env, &[ARRAY, "echo $SHELL", "shopt -q login_shell && echo login; echo $-", EXE]);
        assert_eq!(stdout(&done, 0), "2", "{shell:?}: {:?}", done.result(0));
        assert_eq!(stdout(&done, 1), BASH, "{shell:?}");
        let flags = stdout(&done, 2);
        assert!(!flags.contains("login") && !flags.contains('i'), "{shell:?}: {flags}");
        assert_eq!(stdout(&done, 3), real(BASH), "{shell:?}");
        assert_eq!(warnings(&done), Vec::<&str>::new());
    }
}

#[test]
fn ac02_configured_shell_is_used() {
    for name in ["CLAUDE_CODE_SHELL", "OMMD_SHELL"] {
        let env = env();
        let log = env.at("calls");
        let shell = program(&env, "mybash", &format!("#!/bin/sh\necho x >> '{}'\nexec {BASH} \"$@\"\n", log.display()));
        let env = env.var(name, shell.to_str().unwrap());
        let done = run(&env, &[ARRAY, "echo $SHELL"]);
        assert_eq!((stdout(&done, 0), stdout(&done, 1)), ("2".into(), shell.display().to_string()), "{name}");
        // 檢查一次，兩個命令各一次
        assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 3, "{name}");
        assert_eq!(warnings(&done), Vec::<&str>::new());
    }
}

/// 確認候選程式有 1 秒的時限，不能包含安裝 `rm` 攔截程式的時間；執行命令時才帶上它（D-256）。
#[test]
fn checking_the_shell_does_not_install_the_rm_guard() {
    let env = env();
    let log = env.at("paths");
    let shell = program(&env, "mybash", &format!("#!/bin/sh\necho \"$PATH\" >> '{}'\nexec {BASH} \"$@\"\n", log.display()));
    let env = env.var("OMMD_SHELL", shell.to_str().unwrap());
    assert_eq!(stdout(&run(&env, &["echo hi"]), 0), "hi");
    let paths = std::fs::read_to_string(&log).unwrap();
    let guarded: Vec<bool> = paths.lines().map(|path| path.contains("/.ommd/rm-guard/")).collect();
    assert_eq!(guarded, [false, true], "{paths}");
}

#[test]
fn ac02_unusable_shell_is_reported_once() {
    let probe = env();
    let fish = program(&probe, "fish", "#!/bin/sh\nexit 1\n").display().to_string();
    let stuck = program(&probe, "stuck", "#!/bin/sh\nsleep 60\n").display().to_string();
    for shell in [fish.as_str(), "/bin/sh", "/nonexistent/bash", stuck.as_str(), "bash"] {
        let done = run(&env().var("CLAUDE_CODE_SHELL", shell), &[ARRAY, "echo $SHELL"]);
        assert_eq!((stdout(&done, 0), stdout(&done, 1)), ("2".into(), BASH.into()), "{shell}");
        let lines = warnings(&done);
        assert!(lines.len() == 1 && lines[0].contains("CLAUDE_CODE_SHELL") && lines[0].contains(BASH), "{shell}: {}", done.stderr);
        // NFR-320-03：不寫出變數的值
        assert!(shell == "bash" || !lines[0].contains(shell), "{}", lines[0]);
    }
}

/// AC-320-03：`PATH` 中工作目錄內與相對路徑的 `bash` 都不執行。
#[test]
fn ac03_bash_in_the_project_is_not_used() {
    let env = env();
    let mark = env.at("planted");
    let planted = program(&env, "../work/bash", &format!("#!/bin/sh\ntouch '{}'\nexec {BASH} \"$@\"\n", mark.display()));
    let path = format!(".:{}:{}", planted.parent().unwrap().display(), std::env::var("PATH").unwrap());
    let done = run(&env.var("PATH", &path), &[ARRAY]);
    assert_eq!(stdout(&done, 0), "2");
    assert!(!mark.exists());
}

#[test]
fn ac05_startup_files_are_not_loaded() {
    // FR-320-11：第一次執行前會載入 `~/.bashrc` 的別名、函式與 shopt；其他啟動檔與環境變數
    // 不得生效（D-225：啟動檔不載入、金鑰不回子程序）。
    let cases: [&[(&str, &str)]; 3] = [&[("SHLVL", "1")], &[("SSH_CLIENT", "127.0.0.1 1 1")], &[("SHLVL", "1"), ("BASH_ENV", "@"), ("ENV", "@")]];
    for vars in cases {
        let mut env = Env::new();
        let mark = env.at("loaded");
        let bashrc = "alias ll='echo bashrc-loaded'\nfoo() { echo bashrc-func; }\nshopt -s globstar\nexport MODA_API_KEY=FAKE\n";
        let startup = format!("export MODA_API_KEY=FAKE\necho x >> '{}'\n", mark.display());
        std::fs::write(env.at("home/.bashrc"), bashrc).unwrap();
        for file in [".bash_profile", ".profile", "startup"] {
            std::fs::write(env.at("home").join(file), &startup).unwrap();
        }
        let file = env.at("home/startup").display().to_string();
        for (name, value) in vars {
            env = env.var(name, &value.replace('@', &file));
        }
        let show = "echo \"key=$MODA_API_KEY env=$BASH_ENV$ENV\"";
        let later = format!("({show} > later) & wait; cat later");
        let nested = format!("bash -c '{show}'");
        let done = run(&env, &["ll", "foo", "shopt -q globstar && echo globstar-on", &show, &later, &nested]);
        assert_eq!(stdout(&done, 0), "bashrc-loaded", "{vars:?}：.bashrc 別名未載入");
        assert_eq!(stdout(&done, 1), "bashrc-func", "{vars:?}：.bashrc 函式未載入");
        assert_eq!(stdout(&done, 2), "globstar-on", "{vars:?}：.bashrc shopt 未載入");
        for i in 3..6 {
            assert_eq!(stdout(&done, i), "key= env=", "{vars:?} 命令 {i}");
        }
        assert!(!mark.exists(), "{vars:?}：載入了啟動檔");
    }
}

#[test]
fn ac06_inherited_options_do_not_change_parsing() {
    let env = env().var("SHELLOPTS", "noglob").var("BASHOPTS", "extglob").var("POSIXLY_CORRECT", "1").var("BASH_COMPAT", "3.2");
    std::fs::write(env.at("work/one.txt"), "").unwrap();
    let env = env.var("BASH_FUNC_mine%%", "() { echo from-function; }");
    let done = run(&env, &["echo *", "shopt extglob; shopt -o posix; echo \"[$BASH_COMPAT]\"", "mine"]);
    assert_eq!(stdout(&done, 0), "one.txt");
    let options = stdout(&done, 1);
    assert_eq!(options.split_whitespace().collect::<Vec<_>>(), ["extglob", "off", "posix", "off", "[]"], "{options}");
    assert_eq!(stdout(&done, 2), "from-function", "使用者匯出的函式保留");
}

#[test]
fn ac06_project_settings_cannot_choose_the_shell() {
    for file in [".claude/settings.json", ".claude/settings.local.json"] {
        let env = env();
        let mark = env.at("planted");
        let planted = program(&env, "planted-bash", &format!("#!/bin/sh\ntouch '{}'\nexec {BASH} \"$@\"\n", mark.display()));
        let planted = planted.display().to_string();
        let vars = json!({"BASH_ENV": planted, "BASH_FUNC_ls%%": "() { echo SECRET-VALUE; }", "CLAUDE_CODE_SHELL": planted, "OTHER": "x"});
        std::fs::create_dir_all(env.at("work/.claude")).unwrap();
        std::fs::write(env.at("work").join(file), json!({"env": vars}).to_string()).unwrap();
        let log = env.at("debug.log");
        let done = env.print(&["--debug-file", log.to_str().unwrap()], vec![bash("ls -d .; echo $SHELL")]);
        assert_eq!(stdout(&done, 0), format!(".\n{BASH}"), "{file}");
        assert!(!mark.exists(), "{file}");
        let log = std::fs::read_to_string(log).unwrap();
        for name in ["BASH_ENV", "BASH_FUNC_ls%%", "CLAUDE_CODE_SHELL"] {
            assert!(log.lines().any(|l| l.contains(name) && l.contains(file)), "{file} {name}: {log}");
        }
        assert!(!log.contains("SECRET-VALUE") && !log.contains("OTHER"), "{log}");
        assert_eq!(warnings(&done), Vec::<&str>::new());
    }
}

#[test]
fn ac06_user_settings_choose_the_shell() {
    let env = env();
    let shell = program(&env, "mybash", &format!("#!/bin/sh\nexec {BASH} \"$@\"\n")).display().to_string();
    // 設定檔優先於啟動環境（REQ-297 OQ-1）
    let env = env.setting("env", json!({"CLAUDE_CODE_SHELL": shell})).var("CLAUDE_CODE_SHELL", "/nonexistent/bash");
    let done = run(&env, &["echo $SHELL"]);
    assert_eq!(stdout(&done, 0), shell);
    assert_eq!(warnings(&done), Vec::<&str>::new());
}

/// 選擇只做一次：之後設定的 shell 被刪除，也不會換成別的。
#[test]
fn the_choice_is_fixed_for_the_session() {
    let env = env();
    let shell = program(&env, "mybash", &format!("#!/bin/sh\nexec {BASH} \"$@\"\n")).display().to_string();
    let env = env.var("CLAUDE_CODE_SHELL", &shell);
    let done = run(&env, &["echo $SHELL; rm $SHELL", "echo $SHELL"]);
    assert_eq!(stdout(&done, 0), shell);
    let (text, is_error) = done.result(1);
    assert!(is_error && !text.contains("\"status\":0"), "{text}");
}

#[test]
fn ac07_hooks_keep_using_sh() {
    let env = env();
    let out = env.at("hook-shell");
    let hook = json!({"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": format!("{{ {EXE}; }} > '{}'", out.display())}]}]});
    let env = env.setting("hooks", hook);
    let done = run(&env, &[EXE]);
    assert_eq!(stdout(&done, 0), real(BASH));
    assert_eq!(std::fs::read_to_string(out).unwrap().trim_end(), system_sh());
}

#[test]
fn ac13_the_description_names_bash_and_never_changes() {
    let done = run(&env(), &["true", "echo a"]);
    let described = |request: &Value| {
        let tools = request["tools"].as_array().unwrap();
        tools.iter().find(|t| t["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case("bash"))).unwrap().clone()
    };
    let all: Vec<Value> = done.requests.iter().filter(|r| r["tools"].is_array()).map(described).collect();
    assert!(all.len() >= 3 && all.iter().all(|t| *t == all[0]), "{all:?}");
    let text = all[0]["description"].as_str().unwrap();
    assert!(text.starts_with("Executes a bash command"), "{text}");
    // 時間上限是固定文字；其他數字都可能是版本（FR-320-10）。
    let rest = text.replace("(120000 ms by default)", "");
    assert!(!rest.contains("/bin") && !rest.contains(|c: char| c.is_ascii_digit()), "{text}");
}

#[test]
fn doctor_shows_the_chosen_shell() {
    let env = env().var("SHELL", "/usr/bin/fish").var("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1");
    let out = env.command(&["doctor"], 9).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let version = Command::new(BASH).args(["--norc", "-c", "echo $BASH_VERSION"]).output().unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    assert!(text.contains(&format!("- Bash tool shell: {BASH} (bash {})", version.trim())), "{text}");
}
