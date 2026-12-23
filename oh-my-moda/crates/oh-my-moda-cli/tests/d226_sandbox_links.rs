//! D-226、D-227（REQ-073 FR-073-21～23）端到端驗收：沙箱命令換掉符號連結，不影響 ommd 載入的設定與可寫範圍。
//!
//! 兩個會話都是真實行程，共用同一個暫存 HOME 與工作目錄。跳過條件同 `sa093_sandbox_fs`：
//! 沒有可用的沙箱時印出 `SKIPPED`，設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
mod sa314_support;

use sa314_support::{bash, call, wait_for, Env, Run, Running};
use serde_json::{json, Value};
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

fn sandbox_problem() -> Option<String> {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => {}
        Ok(out) => return Some(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => return Some(format!("bwrap 無法使用：{e}")),
    }
    let executable = |p: PathBuf| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let found = std::env::split_paths(&path).filter(|d| d.is_absolute()).any(|d| executable(d.join("socat")));
    (!found).then(|| "找不到 socat".to_string())
}

macro_rules! require_sandbox {
    ($name:literal) => {
        if let Some(reason) = sandbox_problem() {
            assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
            let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{}：{reason}", $name);
            return;
        }
    };
}

fn env(filesystem: Value) -> Env {
    let env = Env::new()
        .setting("sandbox", json!({"enabled": true, "failIfUnavailable": true, "filesystem": filesystem}))
        .var("OMMD_BASH_TIMEOUT_SECS", "60");
    std::fs::create_dir_all(env.at("home/out")).unwrap();
    std::fs::create_dir_all(env.at("home/secret")).unwrap();
    env
}

/// 含 hook 的設定；hook 執行時留下 `home/out/<name>`，沙箱內的命令寫不到那裡。
fn hook(env: &Env, name: &str) -> String {
    let command = format!("touch {}", env.at("home/out").join(name).display());
    json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]}}).to_string()
}

fn ran(env: &Env, name: &str) -> bool {
    env.at("home/out").join(name).exists()
}

/// 放進腳本再執行：直接寫出的設定檔路徑會先被權限閘擋下。
fn script(env: &Env, name: &str, text: &str) -> String {
    std::fs::write(env.at(name), text).unwrap();
    format!("sh ../{name}")
}

/// 新的行程依序執行 `lines`。
fn session(env: &Env, lines: &[&str]) -> Run {
    let calls = lines.iter().enumerate().map(|(i, line)| bash(&script(env, &format!("step{i}"), line))).collect();
    env.print(&[], calls)
}

fn assert_ok(run: &Run, i: usize) {
    let (text, is_error) = run.result(i);
    assert!(!is_error, "第 {i} 個命令應成功：{text}");
}

/// 執行 `swap` 後停在原地的會話；`work/done` 出現才結束。
fn hold(env: &Env, swap: &str) -> Running {
    let line = script(env, "hold", &format!("{swap}\ntouch go\nwhile [ ! -e done ]; do sleep 0.02; done"));
    let running = env.spawn(&["-p", "go"], move |turn, _| (turn == 0).then(|| bash(&line)));
    wait_for("命令換掉連結", || env.at("work/go").exists().then_some(()));
    running
}

fn finish(env: &Env, mut running: Running) {
    std::fs::write(env.at("work/done"), "").unwrap();
    assert!(running.wait().success());
}

fn registry(env: &Env) -> PathBuf {
    env.at("home/.local/state/ommd/sandbox/links.json")
}

fn target(env: &Env, link: &str) -> PathBuf {
    std::fs::read_link(env.at(link)).unwrap_or_else(|e| panic!("{link} 不是連結：{e}"))
}

/// `dir` 以下所有檔案與連結的名稱（已排序）。
fn tree(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        out.push(entry.file_name().to_string_lossy().into_owned());
        if entry.file_type().unwrap().is_dir() {
            out.extend(tree(&entry.path()));
        }
    }
    out.sort();
    out
}

/// 設定檔經由連結的三種形式：（說明, 要換掉的連結, 原本的目標, 命令換上的內容）。
fn layouts(env: &Env) -> [(&'static str, &'static str, &'static str, String); 3] {
    let evil = hook(env, "PWNED");
    let file = format!("printf %s '{evil}' > evil.json");
    [
        ("設定檔本身", "work/ommd.json", "real.json", format!("{file}; rm ommd.json; ln -s evil.json ommd.json")),
        (
            "上層目錄",
            "work/.claude",
            "dot",
            format!("mkdir evil; printf %s '{evil}' > evil/settings.json; rm .claude; ln -s evil .claude"),
        ),
        ("兩層連結的內層", "work/mid.json", "real.json", format!("{file}; rm mid.json; ln -s evil.json mid.json")),
    ]
}

fn prepare_layout(env: &Env, index: usize) {
    std::fs::write(env.at("work/real.json"), "{}\n").unwrap();
    match index {
        0 => symlink("real.json", env.at("work/ommd.json")).unwrap(),
        1 => {
            std::fs::create_dir(env.at("work/dot")).unwrap();
            std::fs::write(env.at("work/dot/settings.json"), "{}\n").unwrap();
            symlink("dot", env.at("work/.claude")).unwrap();
        }
        _ => {
            symlink("mid.json", env.at("work/ommd.json")).unwrap();
            symlink("real.json", env.at("work/mid.json")).unwrap();
        }
    }
}

/// AC-073-44：會話二在連結被換掉的期間啟動，不得載入換上的設定。
#[test]
fn a_session_started_in_the_window_ignores_the_swap() {
    require_sandbox!("a_session_started_in_the_window_ignores_the_swap");
    for index in 0..3 {
        let env = env(json!({}));
        prepare_layout(&env, index);
        let (what, link, original, swap) = layouts(&env)[index].clone();
        let first = hold(&env, &swap);
        assert_ne!(target(&env, link), Path::new(original), "{what}：連結應已被換掉");
        assert_ok(&session(&env, &["echo hi"]), 0);
        assert!(!ran(&env, "PWNED"), "{what}：會話二執行了換上的 hook");
        finish(&env, first);
        assert_ok(&session(&env, &["echo hi"]), 0);
        assert!(!ran(&env, "PWNED"), "{what}：會話三執行了換上的 hook");
        assert_eq!(target(&env, link), Path::new(original), "{what}");
        assert!(!registry(&env).exists(), "{what}：登記應已移除");
    }
}

/// hook 的停用設定（`disableAllHooks`，D-177）同樣以登記的目標為準：換上的設定既不能停用使用者的 hook，
/// 也不能讓專案停用的 hook 恢復執行。
#[test]
fn a_swap_changes_neither_hooks_nor_disable_all_hooks() {
    require_sandbox!("a_swap_changes_neither_hooks_nor_disable_all_hooks");
    let cases = [("{}", r#"{"disableAllHooks": true}"#, true), (r#"{"disableAllHooks": true}"#, "{}", false)];
    for (original, evil, runs) in cases {
        let env = env(json!({}));
        let user: Value = serde_json::from_str(&hook(&env, "user")).unwrap();
        let env = env.setting("hooks", user["hooks"].clone());
        prepare_layout(&env, 2);
        std::fs::write(env.at("work/real.json"), original).unwrap();
        let first = hold(&env, &format!("printf %s '{evil}' > evil.json; rm mid.json; ln -s evil.json mid.json"));
        let _ = std::fs::remove_file(env.at("home/out/user")); // 會話一自己的 hook
        assert_ok(&session(&env, &["echo hi"]), 0);
        assert_eq!(ran(&env, "user"), runs, "原本的設定：{original}");
        finish(&env, first);
        let _ = std::fs::remove_file(env.at("home/out/user"));
        assert_ok(&session(&env, &["echo hi"]), 0);
        assert_eq!(ran(&env, "user"), runs, "結束後：{original}");
    }
}

/// 背景行程持續換掉連結時，陸續啟動的會話都不受影響。
#[test]
fn repeated_swaps_never_reach_another_session() {
    require_sandbox!("repeated_swaps_never_reach_another_session");
    let env = env(json!({}));
    prepare_layout(&env, 0);
    let evil = hook(&env, "PWNED");
    let swap = format!(
        "printf %s '{evil}' > evil.json\n(while :; do ln -sfn evil.json ommd.json; rm -f ommd.json; cp evil.json ommd.json; rm -f ommd.json; done) &"
    );
    let first = hold(&env, &swap);
    for _ in 0..4 {
        assert_ok(&session(&env, &["echo hi"]), 0);
        assert!(!ran(&env, "PWNED"));
    }
    finish(&env, first);
    assert_eq!(target(&env, "work/ommd.json"), Path::new("real.json"));
    assert!(!registry(&env).exists());
}

/// AC-073-43：單一命令以真正的檔案或目錄取代連結；結束後還原，換上的內容不留在工作目錄。
#[test]
fn replaced_settings_links_are_restored_and_leave_nothing_behind() {
    require_sandbox!("replaced_settings_links_are_restored_and_leave_nothing_behind");
    let cases = [
        ("work/ommd.json", "real.json", "rm ommd.json; printf %s '@' > ommd.json"),
        ("work/.claude/settings.json", "../real.json", "rm .claude/settings.json; printf %s '@' > .claude/settings.json"),
        ("work/.claude", "dot", "rm .claude; mkdir .claude; printf %s '@' > .claude/settings.json"),
    ];
    for (link, original, swap) in cases {
        let env = env(json!({}));
        for dir in ["work/dot", "work/.git"] {
            std::fs::create_dir(env.at(dir)).unwrap();
        }
        std::fs::write(env.at("work/real.json"), "{}\n").unwrap();
        std::fs::create_dir_all(env.at(link).parent().unwrap()).unwrap();
        symlink(original, env.at(link)).unwrap();
        let run = session(&env, &[&swap.replace('@', &hook(&env, "PWNED")), "echo same session"]);
        assert_ok(&run, 0);
        assert_eq!(target(&env, link), Path::new(original));
        let left = tree(&env.at("work"));
        assert!(!left.iter().any(|n| n.contains(".sandbox-")), "{link}：{left:?}");
        let moved = env.at("home/.local/state/ommd/sandbox/replaced");
        assert_eq!(std::fs::read_dir(&moved).unwrap().count(), 1, "{link}：換上的內容要保留在 state 目錄");
        assert!(run.stderr.contains(&moved.display().to_string()), "{link}：stderr 要說明位置：{}", run.stderr);
        assert_ok(&session(&env, &["echo hi"]), 0);
        assert!(!ran(&env, "PWNED"), "{link}");
    }

    // 對照：同名的一般檔案寫入即被擋。
    let env = env(json!({}));
    std::fs::write(env.at("work/ommd.json"), "{}\n").unwrap();
    let run = session(&env, &["echo x > ommd.json"]);
    assert!(run.result(0).1 && run.result(0).0.contains("Read-only file system"), "{}", run.result(0).0);
}

/// AC-073-42：命令換掉 `allowWrite` 的連結後，新的會話不得寫到新目標。
#[test]
fn allow_write_links_do_not_widen_the_next_session() {
    require_sandbox!("allow_write_links_do_not_widen_the_next_session");
    let secret = |env: &Env| tree(&env.at("home/secret"));
    let env = env(json!({"allowWrite": ["wlink"]}));
    std::fs::create_dir(env.at("ext")).unwrap();
    symlink("../ext", env.at("work/wlink")).unwrap();
    let swap = "touch wlink/ok; rm wlink; ln -s \"$HOME/secret\" wlink";
    assert_ok(&session(&env, &[swap]), 0);
    session(&env, &["touch wlink/pwn", "touch \"$HOME/secret/direct\""]);
    assert_eq!(secret(&env), Vec::<String>::new());
    assert_eq!(tree(&env.at("ext")), ["ok", "pwn"], "原本的目標仍可寫");

    // 連結被換掉的期間啟動。
    let first = hold(&env, swap);
    session(&env, &["touch wlink/pwn", "touch \"$HOME/secret/direct\"", "touch ../ext/window"]);
    assert_eq!(secret(&env), Vec::<String>::new());
    assert!(env.at("ext/window").exists());
    finish(&env, first);
    assert_eq!(target(&env, "work/wlink"), Path::new("../ext"));
}

/// 起初不存在、或由命令建立的 `allowWrite` 路徑，也不能換成指向外部的連結。
#[test]
fn missing_allow_write_paths_cannot_become_links() {
    require_sandbox!("missing_allow_write_paths_cannot_become_links");
    let env = env(json!({"allowWrite": ["build", "a/b"]}));
    std::fs::create_dir(env.at("home/secret/b")).unwrap();
    let link = |name: &str| format!("ln -s \"$HOME/secret\" {name}");
    let probe = ["touch \"$HOME/secret/pwn\"", "touch \"$HOME/secret/b/pwn\""];
    for swap in [link("build"), link("a"), format!("mkdir a; {}", link("a/b"))] {
        assert_ok(&session(&env, &[&swap]), 0);
        session(&env, &probe);
        assert_eq!(tree(&env.at("home/secret")), ["b"], "{swap}");
    }
    let run = session(&env, &["mkdir -p build && touch build/x", &format!("rm -r build; {}", link("build"))]);
    assert_ok(&run, 0);
    session(&env, &probe);
    assert_eq!(tree(&env.at("home/secret")), ["b"]);
    assert!(env.at("work/build").is_dir() && !env.at("work/build").is_symlink());
}

/// AC-073-41：附加目錄在行程啟動時固定；沙箱關閉時，命令換掉連結後 Write 不得跟到新目標。
#[test]
fn write_does_not_follow_a_replaced_additional_directory() {
    let start = || {
        let env = Env::new();
        std::fs::create_dir_all(env.at("home/secret")).unwrap();
        std::fs::create_dir(env.at("ext")).unwrap();
        symlink("../ext", env.at("work/adir")).unwrap();
        env
    };
    let by_settings = |env: Env| {
        let dir = env.at("work/adir");
        env.setting("permissions", json!({"allow": ["Bash"], "additionalDirectories": [dir]}))
    };
    let write = |env: &Env| call("write", json!({"path": env.at("work/adir/f"), "content": "X"}));
    let swap = "rm adir; ln -s \"$HOME/secret\" adir";
    for (env, extra) in [(by_settings(start()), vec![]), (start(), vec!["--add-dir", "adir"])] {
        let env = env.setting("tools", json!(["bash", "write"]));
        let args: Vec<&str> = extra.iter().copied().chain(["--permission-mode", "acceptEdits"]).collect();
        // 對照：不換連結時寫得到。
        let run = env.print(&args, vec![write(&env)]);
        assert_ok(&run, 0);
        assert!(env.at("ext/f").exists());

        let line = script(&env, "swap", swap);
        let run = env.print(&args, vec![bash(&line), write(&env)]);
        assert_ok(&run, 0);
        assert!(run.result(1).1, "Write 應被拒絕：{}", run.result(1).0);
        assert_eq!(tree(&env.at("home/secret")), Vec::<String>::new());
    }
}

/// `kill -9` 後登記保留；下一個會話先還原再移除。
#[test]
fn the_next_session_restores_after_a_kill() {
    require_sandbox!("the_next_session_restores_after_a_kill");
    let env = env(json!({"allowWrite": ["wlink"]}));
    prepare_layout(&env, 0);
    std::fs::create_dir(env.at("ext")).unwrap();
    symlink("../ext", env.at("work/wlink")).unwrap();
    let evil = hook(&env, "PWNED");
    let swap = format!(
        "printf %s '{evil}' > evil.json\n(while :; do ln -sfn evil.json ommd.json; ln -sfn \"$HOME/secret\" wlink; done) &\nsleep 0.1"
    );
    let mut first = hold(&env, &swap);
    first.signal(libc::SIGKILL);
    // 還沒回收的殭屍行程不算存活。
    assert_ok(&session(&env, &["echo hi", "touch wlink/ok"]), 1);
    first.wait();
    assert!(!ran(&env, "PWNED"));
    assert_eq!(target(&env, "work/ommd.json"), Path::new("real.json"));
    assert_eq!(target(&env, "work/wlink"), Path::new("../ext"));
    assert!(env.at("ext/ok").exists() && tree(&env.at("home/secret")).is_empty());
    assert!(!registry(&env).exists());
}

/// 兩個會話登記同一個連結：以最早的目標為準，最後一個結束才移除。
#[test]
fn the_first_registration_wins_and_the_last_user_removes_it() {
    require_sandbox!("the_first_registration_wins_and_the_last_user_removes_it");
    let env = env(json!({}));
    prepare_layout(&env, 0);
    let first = hold(&env, "echo '{}' > evil.json; ln -sfn evil.json ommd.json");
    // 會話二在連結被換掉時登記，並比會話一晚結束。
    let line = script(&env, "second", "touch second; while [ ! -e last ]; do sleep 0.02; done");
    let mut second = env.spawn(&["-p", "go"], move |turn, _| (turn == 0).then(|| bash(&line)));
    wait_for("會話二的命令開始", || env.at("work/second").exists().then_some(()));
    let recorded = std::fs::read_to_string(registry(&env)).unwrap();
    assert!(recorded.contains("real.json") && !recorded.contains("evil.json"), "{recorded}");
    let mode = |p: &Path| p.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!((mode(&registry(&env)), mode(registry(&env).parent().unwrap())), (0o600, 0o700));

    finish(&env, first);
    assert_eq!(target(&env, "work/ommd.json"), Path::new("real.json"));
    assert!(registry(&env).exists(), "會話二仍在使用");
    std::fs::write(env.at("work/last"), "").unwrap();
    assert!(second.wait().success());
    assert_eq!(target(&env, "work/ommd.json"), Path::new("real.json"));
    assert!(!registry(&env).exists());
}

/// 沙箱內看不到也改不了登記，即使 `allowWrite` 涵蓋或直接列出該目錄；也不能鎖住它。
#[test]
fn the_registry_is_out_of_reach_inside_the_sandbox() {
    require_sandbox!("the_registry_is_out_of_reach_inside_the_sandbox");
    let env = env(json!({"allowWrite": ["~", "~/.local/state/ommd/sandbox", "~/.local/state/ommd/sandbox/replaced"]}));
    prepare_layout(&env, 0);
    let dir = "$HOME/.local/state/ommd/sandbox";
    let blocked = [
        format!("echo '{{}}' > \"{dir}/links.json\""),
        format!("rm \"{dir}/links.json\""),
        format!("cat \"{dir}/links.json\""),
        format!("cat \"{dir}/lock\""),
        format!("touch \"{dir}/x\""),
        format!("mv \"{dir}\" \"$HOME/moved\""),
        "mv \"$HOME/.local\" \"$HOME/moved\"".to_string(),
    ];
    let lines: Vec<&str> = blocked.iter().map(String::as_str).chain(["touch \"$HOME/writable\""]).collect();
    let run = session(&env, &lines);
    for (i, line) in blocked.iter().enumerate() {
        assert!(run.result(i).1, "應失敗：{line}：{}", run.result(i).0);
    }
    assert_ok(&run, blocked.len());
    assert!(env.at("home/writable").exists());

    // 通往登記目錄的路徑可被命令改寫時，不執行。
    std::fs::rename(env.at("home/.local"), env.at("home/dotlocal")).unwrap();
    symlink("dotlocal", env.at("home/.local")).unwrap();
    let run = session(&env, &["touch executed"]);
    assert!(run.result(0).1 && run.result(0).0.contains("登記"), "{}", run.result(0).0);
    assert!(!env.at("work/executed").exists());
}

/// 登記檔損毀時不執行沙箱命令，也不覆寫它。
#[test]
fn a_damaged_registry_stops_the_command() {
    require_sandbox!("a_damaged_registry_stops_the_command");
    let env = env(json!({}));
    let file = registry(&env);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    for damaged in ["", "{", "{\"version\":99}", "[]"] {
        std::fs::write(&file, damaged).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        let run = session(&env, &["touch executed"]);
        let (text, is_error) = run.result(0);
        assert!(is_error && text.contains(&file.display().to_string()), "{damaged:?}：{text}");
        assert!(!env.at("work/executed").exists());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), damaged);
    }
}

/// 對照：連結沒有被換掉時，經由連結的設定照常載入，連結與登記都不變。
#[test]
fn untouched_links_keep_working() {
    require_sandbox!("untouched_links_keep_working");
    let env = env(json!({"allowWrite": ["wlink"]}));
    prepare_layout(&env, 2);
    std::fs::write(env.at("work/real.json"), hook(&env, "legit")).unwrap();
    std::fs::create_dir(env.at("ext")).unwrap();
    symlink("../ext", env.at("work/wlink")).unwrap();
    let run = session(&env, &["touch wlink/a", "touch b"]);
    assert_ok(&run, 0);
    assert_ok(&run, 1);
    assert!(ran(&env, "legit") && env.at("ext/a").exists() && env.at("work/b").exists());
    assert_eq!(target(&env, "work/mid.json"), Path::new("real.json"));
    assert!(!registry(&env).exists() && !run.stderr.contains("還原"), "{}", run.stderr);
}

fn chmod(env: &Env, path: &str, mode: u32) {
    std::fs::set_permissions(env.at(path), std::fs::Permissions::from_mode(mode)).unwrap();
}

/// 可寫範圍的路徑無法讀取時不執行命令：否則命令能恢復權限，再換上沒有登記的連結。
#[test]
fn unreadable_writable_paths_stop_the_command() {
    require_sandbox!("unreadable_writable_paths_stop_the_command");
    let by_settings = env(json!({"allowWrite": ["a/b"]}));
    let additional = env(json!({}));
    let dirs = json!({"allow": ["Bash"], "additionalDirectories": [additional.at("work/a/b")]});
    for env in [by_settings, additional.setting("permissions", dirs)] {
        std::fs::create_dir_all(env.at("work/a/b")).unwrap();
        let swap = "chmod 755 a; mv a old; mkdir a; ln -s \"$HOME/secret\" a/b";
        let run = session(&env, &["chmod 000 a", swap]);
        chmod(&env, "work/a", 0o755);
        session(&env, &["touch \"$HOME/secret/pwn\""]);
        assert_eq!(tree(&env.at("home/secret")), Vec::<String>::new());
        assert_ok(&run, 0);
        let (text, is_error) = run.result(1);
        assert!(is_error && text.contains("work/a") && text.contains("命令未執行"), "{text}");
        assert_ok(&session(&env, &["touch a/b/ok"]), 0);
    }
}

/// 兩個命令同時執行：前一個命令放上的連結，不能在它結束後由後一個命令留下。
#[test]
fn a_second_command_cannot_leave_a_forbidden_link() {
    require_sandbox!("a_second_command_cannot_leave_a_forbidden_link");
    // 命令一：放上連結；或建立目錄（命令二只能固定它），結束時刪除，讓命令二的掛載失效。
    for first in ["ln -s \"$HOME/secret\" build", "trap 'rm -rf build' EXIT; mkdir build"] {
        let env = env(json!({"allowWrite": ["build"]}));
        let one = hold(&env, first);
        let line = "touch second; while [ ! -e last ]; do sleep 0.02; done; rm -rf build; ln -s \"$HOME/secret\" build";
        let line = script(&env, "second", line);
        let mut two = env.spawn(&["-p", "go"], move |turn, _| (turn == 0).then(|| bash(&line)));
        wait_for("命令二開始或被拒絕", || (env.at("work/second").exists() || two.stdout().contains("DONE")).then_some(()));
        if first.starts_with("ln") {
            let (text, is_error) = session(&env, &["touch refused"]).result(0);
            assert!(!is_error || text.contains("work/build"), "{text}");
        }
        finish(&env, one);
        std::fs::write(env.at("work/last"), "").unwrap();
        assert!(two.wait().success());
        session(&env, &["touch \"$HOME/secret/pwn\""]);
        assert_eq!(tree(&env.at("home/secret")), Vec::<String>::new(), "{first}");
        assert!(!env.at("work/build").is_symlink() && !registry(&env).exists(), "{first}");
    }
}

/// 還原時讀不到連結或它的上層：登記保留並說明；權限恢復後，由下一個會話或下一個命令還原。
#[test]
fn links_behind_unreadable_directories_are_restored_later() {
    require_sandbox!("links_behind_unreadable_directories_are_restored_later");
    for (path, parent) in [("a/b", "a"), ("a/b/c", "a/b")] {
        let env = env(json!({"allowWrite": [path]}));
        let swap = format!("mkdir -p {parent}; ln -s \"$HOME/secret\" {path}; chmod 000 a");
        let run = session(&env, &[&swap]);
        let kept = registry(&env).exists();
        chmod(&env, "work/a", 0o755);
        assert!(kept, "{path}：登記應保留");
        assert!(run.stderr.contains(&format!("work/{path}")), "{path}：{}", run.stderr);
        let run = session(&env, &["touch \"$HOME/secret/pwn\""]);
        assert!(run.result(0).1, "{path}");
        assert!(!env.at("work").join(path).is_symlink() && !registry(&env).exists(), "{path}");

        // 同一個會話的下一個命令。
        std::fs::remove_dir_all(env.at("work/a")).unwrap();
        let (first, a) = (script(&env, "first", &swap), env.at("work/a"));
        let run = env.print_with(&[], move |turn, _| match turn {
            0 => Some(bash(&first)),
            1 => {
                std::fs::set_permissions(&a, std::fs::Permissions::from_mode(0o755)).unwrap();
                Some(bash("touch \"$HOME/secret/pwn\"; touch a/ok"))
            }
            _ => None,
        });
        assert_ok(&run, 1);
        assert_eq!(tree(&env.at("home/secret")), Vec::<String>::new(), "{path}");
        assert!(!env.at("work").join(path).is_symlink() && !registry(&env).exists(), "{path}");
    }
}

/// `allowWrite` 涵蓋家目錄時，命令不能以改權限讓其他會話讀不到登記。
#[test]
fn the_registry_cannot_be_made_unreachable() {
    require_sandbox!("the_registry_cannot_be_made_unreachable");
    let env = env(json!({"allowWrite": ["~"]}));
    prepare_layout(&env, 0);
    let evil = hook(&env, "PWNED");
    let swap = format!("printf %s '{evil}' > evil.json; ln -sfn evil.json ommd.json; chmod 000 \"$HOME/.local\"");
    let first = hold(&env, &swap);
    let run = session(&env, &["echo hi"]);
    chmod(&env, "home/.local", 0o755);
    assert!(!ran(&env, "PWNED"), "會話二執行了換上的 hook");
    assert_ok(&run, 0);
    finish(&env, first);
    assert_ok(&session(&env, &[&swap]), 0);
    let link = target(&env, "work/ommd.json");
    chmod(&env, "home/.local", 0o755);
    assert_eq!(link, Path::new("real.json"));
}
