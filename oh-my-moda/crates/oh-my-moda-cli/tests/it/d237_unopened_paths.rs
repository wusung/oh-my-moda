//! D-237（REQ-073 FR-073-21，AC-073-45～47）：`allowWrite` 與附加目錄經過符號連結或無法解析時，
//! 沙箱不開放該路徑並警告一次，其他命令照常執行；不開放的附加目錄對 Write 也不算工作目錄。
//!
//! 跳過條件同 `d226_sandbox_links`。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, call, Call, Env, Run};
use serde_json::{json, Value};
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// 每個警告都有的文字。
const WARNING: &str = "沙箱內不開放寫入";

fn has_sandbox(test: &str) -> bool {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    let bwrap = Command::new("bwrap").args(PROBE).output().is_ok_and(|out| out.status.success());
    if !bwrap {
        assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "bwrap 無法使用");
        let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：bwrap 無法使用");
    }
    bwrap
}

/// 路徑寫在哪裡。
#[derive(Debug, Clone, Copy)]
enum Source {
    AllowWrite,
    Settings,
    Flag,
}

const SOURCES: [Source; 3] = [Source::AllowWrite, Source::Settings, Source::Flag];

fn sandbox(filesystem: Value) -> Value {
    json!({"enabled": true, "failIfUnavailable": true, "filesystem": filesystem})
}

/// `ext`、`home/secret` 是工作目錄外的一般目錄。
fn new_env() -> Env {
    let env = Env::new().setting("sandbox", sandbox(json!({})));
    for dir in ["ext", "home/secret"] {
        std::fs::create_dir_all(env.at(dir)).unwrap();
    }
    env
}

/// 以 `source` 列出 `paths`，回傳環境與要加的參數。
fn listing(env: Env, source: Source, paths: &[&Path]) -> (Env, Vec<String>) {
    match source {
        Source::AllowWrite => (env.setting("sandbox", sandbox(json!({"allowWrite": paths}))), Vec::new()),
        Source::Settings => (env.setting("permissions", json!({"allow": ["Bash"], "additionalDirectories": paths})), Vec::new()),
        Source::Flag => (env, paths.iter().flat_map(|p| ["--add-dir".to_string(), p.display().to_string()]).collect()),
    }
}

/// 每一行放進腳本再執行，路徑才不會先被文字檢查擋下。
fn scripts(env: &Env, lines: &[String]) -> Vec<Call> {
    let step = |(i, line): (usize, &String)| {
        std::fs::write(env.at(&format!("step{i}")), line).unwrap();
        bash(&format!("sh '{}'", env.at(&format!("step{i}")).display()))
    };
    lines.iter().enumerate().map(step).collect()
}

fn run(env: &Env, args: &[String], lines: &[String]) -> Run {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    env.print(&args, scripts(env, lines))
}

fn touch(path: &Path) -> String {
    format!("touch '{}'", path.display())
}

fn warnings(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|line| line.contains(WARNING)).collect()
}

fn assert_ok(run: &Run, i: usize, what: &str) {
    let (text, is_error) = run.result(i);
    assert!(!is_error, "{what}：第 {i} 個命令應成功：{text}\n{}", run.stderr);
}

/// 寫入必須是被唯讀檔案系統擋下，不是整個命令沒有執行。
fn assert_read_only(run: &Run, i: usize, what: &str) {
    let (text, is_error) = run.result(i);
    assert!(is_error && text.contains("Read-only file system"), "{what}：第 {i} 個命令應被唯讀擋下：{text}\n{}", run.stderr);
}

fn is_empty(dir: &Path) -> bool {
    std::fs::read_dir(dir).unwrap().next().is_none()
}

fn chmod(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// 建立連結並回傳設定要寫的路徑；實際位置都是 `ext`。
type Layout = fn(&Env) -> PathBuf;

const LAYOUTS: [(&str, Layout); 4] = [
    ("本身在專案外", |env| {
        symlink("ext", env.at("link")).unwrap();
        env.at("link")
    }),
    ("本身在專案內", |env| {
        symlink("../ext", env.at("work/link")).unwrap();
        env.at("work/link")
    }),
    ("上層在專案外", |env| {
        std::fs::create_dir(env.at("top")).unwrap();
        std::fs::rename(env.at("ext"), env.at("top/ext")).unwrap();
        symlink("top/ext", env.at("ext")).unwrap();
        symlink("top", env.at("up")).unwrap();
        env.at("up/ext")
    }),
    ("上層在專案內", |env| {
        std::fs::create_dir(env.at("top")).unwrap();
        std::fs::rename(env.at("ext"), env.at("top/ext")).unwrap();
        symlink("top/ext", env.at("ext")).unwrap();
        symlink("../top", env.at("work/up")).unwrap();
        env.at("work/up/ext")
    }),
];

/// AC-073-45：經過連結的路徑不開放，連結路徑與實際路徑都不能寫；工作目錄照常，警告一次。
#[test]
fn linked_paths_are_not_opened() {
    if !has_sandbox("linked_paths_are_not_opened") {
        return;
    }
    for source in SOURCES {
        for (name, layout) in LAYOUTS {
            let what = format!("{source:?}、{name}");
            let env = new_env();
            let path = layout(&env);
            let real = env.at("ext").canonicalize().unwrap();
            let (env, args) = listing(env, source, &[&path]);
            let run = run(&env, &args, &[touch(&path.join("a")), touch(&real.join("b")), "touch ok".to_string()]);
            assert_read_only(&run, 0, &what);
            assert_read_only(&run, 1, &what);
            assert_ok(&run, 2, &what);
            assert!(is_empty(&real) && env.at("work/ok").exists(), "{what}");
            let found = warnings(&run);
            assert_eq!(found.len(), 1, "{what}：{}", run.stderr);
            assert!(found[0].contains(&path.display().to_string()) && found[0].contains(&real.display().to_string()), "{what}：{}", found[0]);
        }
    }
}

/// AC-073-45：系統建立的連結（`/var/run`）與本身是連結的家目錄，同樣不開放。
#[test]
fn system_links_and_a_linked_home_are_not_opened() {
    if !has_sandbox("system_links_and_a_linked_home_are_not_opened") {
        return;
    }
    let mut env = new_env();
    std::fs::create_dir(env.at("home/wk")).unwrap();
    symlink("home", env.at("homelink")).unwrap();
    env.use_home("homelink");
    let env = env.setting("sandbox", sandbox(json!({"allowWrite": ["~/wk"]})));
    let result = run(&env, &[], &[touch(&env.at("home/wk/a")), "touch ok".to_string()]);
    assert_read_only(&result, 0, "家目錄是連結");
    assert_ok(&result, 1, "家目錄是連結");
    assert!(warnings(&result).len() == 1 && result.stderr.contains("~/wk"), "{}", result.stderr);

    // SAFETY: getuid 沒有前提條件，也不會失敗。
    let runtime = PathBuf::from(format!("/var/run/user/{}", unsafe { libc::getuid() }));
    let Ok(dir) = tempfile::tempdir_in(&runtime) else {
        let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）系統連結：{} 不能寫入", runtime.display());
        return;
    };
    if !Path::new("/var/run").is_symlink() {
        return;
    }
    let (env, args) = listing(new_env(), Source::AllowWrite, &[dir.path()]);
    let result = run(&env, &args, &[touch(&dir.path().join("a")), "touch ok".to_string()]);
    assert_read_only(&result, 0, "系統連結");
    assert_ok(&result, 1, "系統連結");
    assert!(is_empty(dir.path()) && warnings(&result).len() == 1, "{}", result.stderr);
}

/// AC-073-45 對照：一般目錄、另外列出實際路徑、連結指向專案內、還不存在或上層是檔案，都沒有警告。
#[test]
fn ordinary_paths_stay_open_without_warnings() {
    if !has_sandbox("ordinary_paths_stay_open_without_warnings") {
        return;
    }
    for source in SOURCES {
        let env = new_env();
        let ext = env.at("ext");
        let (env, args) = listing(env, source, &[&ext]);
        let result = run(&env, &args, &[touch(&ext.join("a"))]);
        assert_ok(&result, 0, &format!("{source:?} 一般目錄"));
        assert!(ext.join("a").exists() && warnings(&result).is_empty(), "{source:?}：{}", result.stderr);

        let env = new_env();
        symlink("ext", env.at("link")).unwrap();
        let (link, ext) = (env.at("link"), env.at("ext"));
        let (env, args) = listing(env, source, &[&link, &ext]);
        let result = run(&env, &args, &[touch(&link.join("a"))]);
        assert_ok(&result, 0, &format!("{source:?} 連結與實際路徑都列出"));
        assert!(ext.join("a").exists() && warnings(&result).is_empty(), "{source:?}：{}", result.stderr);

        let env = new_env();
        std::fs::create_dir(env.at("work/sub")).unwrap();
        symlink("sub", env.at("work/link")).unwrap();
        let link = env.at("work/link");
        let (env, args) = listing(env, source, &[&link]);
        let result = run(&env, &args, &[touch(&link.join("a"))]);
        assert_ok(&result, 0, &format!("{source:?} 連結指向專案內"));
        assert!(env.at("work/sub/a").exists() && warnings(&result).is_empty(), "{source:?}：{}", result.stderr);
    }
    let env = new_env();
    std::fs::write(env.at("file"), "").unwrap();
    let (missing, under_file) = (env.at("missing/x"), env.at("file/x"));
    for source in [Source::AllowWrite, Source::Settings] {
        let (env, args) = listing(new_env(), source, &[&missing, &under_file]);
        let result = run(&env, &args, &["touch ok".to_string()]);
        assert_ok(&result, 0, "不存在的路徑");
        assert!(warnings(&result).is_empty(), "{source:?}：{}", result.stderr);
    }
}

/// AC-073-45 對照：工作目錄本身或上層是連結時照常使用；以相對路徑列出的子目錄也不受影響。
#[test]
fn a_linked_working_directory_stays_writable() {
    if !has_sandbox("a_linked_working_directory_stays_writable") {
        return;
    }
    for (from, to, link) in [("work", "real", "work"), ("work", "outer/work", "work")] {
        let env = new_env();
        std::fs::create_dir_all(env.at(to).parent().unwrap()).unwrap();
        std::fs::rename(env.at(from), env.at(to)).unwrap();
        if to == "outer/work" {
            symlink("outer", env.at("up")).unwrap();
            symlink("up/work", env.at(link)).unwrap();
        } else {
            symlink(to, env.at(link)).unwrap();
        }
        std::fs::create_dir(env.at("work/sub")).unwrap();
        let env = env.setting("sandbox", sandbox(json!({"allowWrite": ["sub"]})));
        let lines = [touch(&env.at("work/a")), touch(&env.at(to).join("b")), "touch sub/c".to_string(), touch(&env.at("ext/d"))];
        let result = run(&env, &[], &lines);
        (0..3).for_each(|i| assert_ok(&result, i, to));
        assert_read_only(&result, 3, to);
        assert!(warnings(&result).is_empty(), "{to}：{}", result.stderr);
    }
}

/// AC-073-45：兩個命令與一個子代理只警告一次，而且不進 stdout。
#[test]
fn the_warning_is_printed_once_and_only_to_stderr() {
    if !has_sandbox("the_warning_is_printed_once_and_only_to_stderr") {
        return;
    }
    for format in ["json", "stream-json"] {
        let env = new_env();
        symlink("ext", env.at("link")).unwrap();
        let link = env.at("link");
        let settings = json!({"allow": ["Bash", "Agent"]});
        let env = env.setting("permissions", settings).setting("sandbox", sandbox(json!({"allowWrite": [link]})));
        let step = AtomicUsize::new(0);
        let script = move |_: usize, _: &[_]| match step.fetch_add(1, Ordering::SeqCst) {
            0 => Some(bash("touch first")),
            1 => Some(call("Agent", json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"}))),
            2 => Some(bash("touch agent")),
            4 => Some(bash("touch second")),
            _ => None,
        };
        let result = env.print_with(&["--output-format", format], script);
        for file in ["first", "agent", "second"] {
            assert!(env.at("work").join(file).exists(), "{format}：{file} 沒有執行：{}\n{}", result.stdout, result.stderr);
        }
        assert_eq!(warnings(&result).len(), 1, "{format}：{}", result.stderr);
        assert!(!result.stdout.contains(WARNING), "{format}：{}", result.stdout);
        let lines: Vec<&str> = result.stdout.lines().filter(|line| !line.trim().is_empty()).collect();
        assert!(!lines.is_empty(), "{format}");
        if format == "json" {
            serde_json::from_str::<Value>(&result.stdout).unwrap_or_else(|e| panic!("{e}：{}", result.stdout));
        } else {
            lines.iter().for_each(|line| drop(serde_json::from_str::<Value>(line).unwrap_or_else(|e| panic!("{e}：{line}"))));
        }
    }
}

/// AC-073-46：沒有權限或連結迴圈的路徑只是不開放；同時列出的一般目錄可寫。
#[test]
fn unresolvable_paths_do_not_stop_other_commands() {
    if !has_sandbox("unresolvable_paths_do_not_stop_other_commands") {
        return;
    }
    for source in [Source::AllowWrite, Source::Settings] {
        for item in ["locked/x", "loop", "work/a/b"] {
            let env = new_env();
            std::fs::create_dir_all(env.at("locked/x")).unwrap();
            std::fs::create_dir_all(env.at("work/a/b")).unwrap();
            symlink("loop", env.at("loop")).unwrap();
            let (path, ext) = (env.at(item), env.at("ext"));
            let (env, args) = listing(env, source, &[&path, &ext]);
            chmod(&env.at("locked"), 0o000);
            chmod(&env.at("work/a"), 0o000);
            let result = run(&env, &args, &["touch ok".to_string(), touch(&ext.join("a"))]);
            chmod(&env.at("locked"), 0o755);
            chmod(&env.at("work/a"), 0o755);
            let what = format!("{source:?} {item}");
            assert_ok(&result, 0, &what);
            assert_ok(&result, 1, &what);
            let found = warnings(&result);
            assert_eq!(found.len(), 1, "{what}：{}", result.stderr);
            assert!(found[0].contains(&path.display().to_string()) && found[0].contains("無法解析"), "{what}：{}", found[0]);
        }
    }
    // 對照：`denyRead`、`denyWrite` 無法解析時仍拒絕執行。
    for list in ["denyRead", "denyWrite"] {
        let env = new_env();
        std::fs::create_dir_all(env.at("locked/x")).unwrap();
        let path = env.at("locked/x");
        let env = env.setting("sandbox", sandbox(json!({list: [path]})));
        chmod(&env.at("locked"), 0o000);
        let result = run(&env, &[], &["touch ok".to_string()]);
        chmod(&env.at("locked"), 0o755);
        let (text, is_error) = result.result(0);
        assert!(is_error && text.contains("locked") && text.contains("命令未執行"), "{list}：{text}");
        assert!(!env.at("work/ok").exists(), "{list}");
    }
}

/// AC-073-46：會話中恢復權限也不重新判斷；新的會話才開放。
#[test]
fn a_path_readable_again_opens_in_the_next_session() {
    if !has_sandbox("a_path_readable_again_opens_in_the_next_session") {
        return;
    }
    let env = new_env();
    std::fs::create_dir_all(env.at("locked/x")).unwrap();
    let (locked, path) = (env.at("locked"), env.at("locked/x"));
    let (env, args) = listing(env, Source::AllowWrite, &[&path]);
    let calls = scripts(&env, &["touch ok".to_string(), touch(&path.join("a"))]);
    chmod(&locked, 0o000);
    let opened = locked.clone();
    let result = env.print_with(&[], move |turn, _| {
        if turn == 1 {
            chmod(&opened, 0o700);
        }
        calls.get(turn).cloned()
    });
    assert_ok(&result, 0, "沒有權限");
    assert_read_only(&result, 1, "恢復權限後的同一個會話");
    assert_ok(&run(&env, &args, &[touch(&path.join("a"))]), 0, "新的會話");
    assert!(path.join("a").exists());
}

/// AC-073-47：會話中另一個程式把原本開放的目錄換成連結，下一個命令起不再開放；換回來也不恢復。
#[test]
fn a_directory_replaced_during_the_session_is_closed() {
    if !has_sandbox("a_directory_replaced_during_the_session_is_closed") {
        return;
    }
    for source in SOURCES {
        let env = new_env();
        let (ext, old, secret) = (env.at("ext"), env.at("old"), env.at("home/secret"));
        let (env, args) = listing(env, source, &[&ext]);
        let calls = scripts(&env, &[touch(&ext.join("a")), touch(&ext.join("b")), touch(&ext.join("c")), "touch ok".to_string()]);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let (dir, moved, target) = (ext.clone(), old.clone(), secret.clone());
        let result = env.print_with(&args, move |turn, _| {
            if turn == 1 {
                std::fs::rename(&dir, &moved).unwrap();
                symlink(&target, &dir).unwrap();
            } else if turn == 2 {
                std::fs::remove_file(&dir).unwrap();
                std::fs::rename(&moved, &dir).unwrap();
            }
            calls.get(turn).cloned()
        });
        let what = format!("{source:?}");
        assert_ok(&result, 0, &what);
        assert_read_only(&result, 1, &what);
        assert_read_only(&result, 2, &what);
        assert_ok(&result, 3, &what);
        assert!(is_empty(&secret) && ext.join("a").exists(), "{what}");
        assert_eq!(warnings(&result).len(), 1, "{what}：{}", result.stderr);
    }
}

/// AC-073-47：不開放的附加目錄對 Write 也不算工作目錄；一般目錄、沙箱關閉與 bypassPermissions 照常。
#[test]
fn write_needs_approval_in_an_unopened_additional_directory() {
    if !has_sandbox("write_needs_approval_in_an_unopened_additional_directory") {
        return;
    }
    // （說明, 列出的是連結, 沙箱啟用, 權限模式, 寫得進去）
    let cases = [
        ("連結", true, true, "acceptEdits", false),
        ("對照：一般目錄", false, true, "acceptEdits", true),
        ("對照：沙箱關閉", true, false, "acceptEdits", true),
        ("對照：bypassPermissions", true, true, "bypassPermissions", true),
    ];
    for (name, linked, enabled, mode, written) in cases {
        for source in [Source::Settings, Source::Flag] {
            let env = new_env();
            symlink("home/secret", env.at("link")).unwrap();
            let path = if linked { env.at("link") } else { env.at("home/secret") };
            let env = env.setting("sandbox", json!({"enabled": enabled})).setting("tools", json!(["bash", "read", "write"]));
            let (env, mut args) = listing(env, source, &[&path]);
            args.extend(["--permission-mode".to_string(), mode.to_string()]);
            std::fs::write(env.at("home/secret/old"), "READABLE").unwrap();
            let calls = vec![
                call("write", json!({"path": path.join("f"), "content": "X"})),
                call("read", json!({"path": path.join("old")})),
                call("write", json!({"path": env.at("work/ok"), "content": "X"})),
            ];
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let result = env.print(&args, calls);
            let what = format!("{name}（{source:?}）");
            assert_eq!(result.result(0).1, !written, "{what}：{}", result.result(0).0);
            assert_eq!(env.at("home/secret/f").exists(), written, "{what}");
            assert!(result.result(1).0.contains("READABLE"), "{what}：讀取不變：{}", result.result(1).0);
            assert_ok(&result, 2, &what);
        }
    }
}
