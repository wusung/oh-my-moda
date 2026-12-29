//! SA-093（REQ-073）端到端驗收：Bash 命令在 bubblewrap 內執行，檔案存取由作業系統限制。
//!
//! 以 127.0.0.1 模型 stub 觸發 Bash，直接看磁碟結果。HOME、工作目錄與暫存目錄都在同一個暫存目錄下，
//! 不碰真實家目錄。需要真實沙箱的測試在 `bwrap` 無法使用時印出 `SKIPPED` 與原因，不代表通過；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;
use crate::sa314_support::{bash, call, wait_for, Call, Env, Run};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use crate::sa314_support;

const NOTICE: &str = "NO sandbox and NO path isolation";
const NOTE_KEY: &str = "sandbox.filesystem.allowWrite";

/// `bwrap` 能否建立沙箱。
fn probe_bwrap() -> Result<(), String> {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => Err(format!("bwrap 無法使用：{e}")),
    }
}

/// 與產品的 `availability.rs` 條件相同：`bwrap` 可用（網路隔離不需要 `socat`，SA-336）。
fn probe_sandbox() -> Result<(), String> {
    probe_bwrap()
}

fn available(test: &str, probe: Result<(), String>) -> bool {
    let Err(reason) = probe else { return true };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    // 直接寫 stderr：`eprintln!` 會被測試框架攔下。
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：{reason}");
    false
}

macro_rules! require_bwrap {
    ($name:literal) => {
        if !available($name, probe_sandbox()) {
            return;
        }
    };
}

fn env(sandbox: Value) -> Env {
    Env::new().setting("sandbox", sandbox).var("OMMD_TRUST_WORKSPACE", "1")
}

fn enabled() -> Env {
    env(json!({"enabled": true}))
}

fn run(env: &Env, commands: &[&str]) -> Run {
    env.print(&[], commands.iter().map(|c| bash(c)).collect())
}

fn python(code: &str) -> String {
    format!("python3 -c \"{code}\"")
}

fn assert_failed(run: &Run, i: usize) {
    let (text, is_error) = run.result(i);
    assert!(is_error, "第 {i} 個命令應失敗：{text}");
}

fn assert_ok(run: &Run, i: usize) {
    let (text, is_error) = run.result(i);
    assert!(!is_error, "第 {i} 個命令應成功：{text}");
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// 把 `script` 做成 PATH 最前面的 `name`。
fn with_program(env: Env, name: &str, script: &str) -> Env {
    let bin = env.at("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let file = bin.join(name);
    std::fs::write(&file, script).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    env.var("PATH", &path)
}

/// 以替身取代 `bwrap` 與 `socat`，結果不受機器上有沒有安裝影響。
fn with_fake_bwrap(env: Env, script: &str) -> Env {
    with_program(with_program(env, "socat", "#!/bin/sh\nexit 1\n"), "bwrap", script)
}

fn find(name: &str) -> Option<PathBuf> {
    let executable = |p: &PathBuf| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    std::env::split_paths(&std::env::var_os("PATH")?).filter(|d| d.is_absolute()).map(|d| d.join(name)).find(executable)
}

fn which(name: &str) -> PathBuf {
    find(name).unwrap()
}

/// 把每一行放進腳本再執行：直接寫出的路徑會先被文字檢查擋下，測不到沙箱。
fn run_scripts(env: &Env, args: &[&str], lines: &[&str]) -> Run {
    let step = |(i, line): (usize, &&str)| {
        std::fs::write(env.at(&format!("step{i}")), line).unwrap();
        bash(&format!("sh ../step{i}"))
    };
    env.print(args, lines.iter().enumerate().map(step).collect())
}

/// 命令列含 `marker` 的行程。
fn processes(marker: &str) -> Vec<String> {
    let dirs = std::fs::read_dir("/proc").unwrap().flatten();
    dirs.filter_map(|e| std::fs::read(e.path().join("cmdline")).ok())
        .map(|c| String::from_utf8_lossy(&c).replace('\0', " "))
        .filter(|c| c.contains(marker))
        .collect()
}

/// AC-073-01、07：直接與間接寫入都擋下，工作目錄與 `$TMPDIR` 可寫。
#[test]
fn writes_outside_are_blocked_by_the_os() {
    require_bwrap!("writes_outside_are_blocked_by_the_os");
    let env = enabled();
    let tmp_file = format!("/tmp/ommd-sa093-{}", std::process::id());
    let outside = [
        "touch $HOME/esc".to_string(),
        "sh -c 'touch $HOME/esc'".to_string(),
        "cd .. && touch esc".to_string(),
        "env touch ../esc".to_string(),
        "ln -s .. up && touch up/esc".to_string(),
        "true | tee ../esc".to_string(),
        python("import os; open(os.environ['HOME'] + '/esc', 'w')"),
        format!("touch {tmp_file}"),
    ];
    let inside = ["touch ./ok.txt", "f=$(mktemp) && echo hi > $f && cat $f", "echo x > $OMMD_SCRATCHPAD_DIR/s && cat $OMMD_SCRATCHPAD_DIR/s"];
    let commands: Vec<&str> = outside.iter().map(String::as_str).chain(inside).collect();
    let run = run(&env, &commands);
    for i in 0..outside.len() {
        assert_failed(&run, i);
        let result: Value = serde_json::from_str(&run.result(i).0).unwrap();
        assert!(result["stderr"].as_str().unwrap().contains("Read-only file system"), "{result}");
        let note = result["note"].as_str().unwrap();
        assert!(note.contains(NOTE_KEY) && !note.contains('\n'), "{note}");
        assert!(!result["stderr"].as_str().unwrap().contains(NOTE_KEY), "原本的 stderr 不得改動：{result}");
    }
    for i in outside.len()..commands.len() {
        assert_ok(&run, i);
    }
    assert!(!env.at("home/esc").exists() && !env.at("esc").exists() && !Path::new(&tmp_file).exists());
    assert_eq!(names(&env.at("work")), ["ok.txt", "up"], "不得留下佔位檔");
    assert!(!run.stderr.contains(NOTICE), "{}", run.stderr);
}

/// AC-073-06、08：停用時等同沒有沙箱，`ommd sandbox` 說明停用。
#[test]
fn disabled_sandbox_changes_nothing() {
    let env = env(json!({"enabled": false, "failIfUnavailable": true}));
    let run = run(&env, &["touch $HOME/a", "cd .. && touch b"]);
    assert_ok(&run, 0);
    assert_ok(&run, 1);
    assert!(env.at("home/a").exists() && env.at("b").exists());
    let out = env.command(&["sandbox"], 9).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("沙箱：已停用") && text.contains("警告：sandbox.enabled 為 false"), "{text}");
}

#[test]
fn configured_directories_are_writable() {
    require_bwrap!("configured_directories_are_writable");
    let mut env = enabled();
    for dir in ["allowed", "added", "extra"] {
        std::fs::create_dir(env.at(dir)).unwrap();
    }
    let extra = env.at("extra");
    env = env.setting("sandbox", json!({"enabled": true, "filesystem": {"allowWrite": ["../allowed", "../missing"]}}));
    env = env.setting("permissions", json!({"allow": ["Bash"], "additionalDirectories": [extra]}));
    let added = env.at("added");
    let calls = ["touch ../allowed/a", "touch ../added/a", "touch ../extra/a", "mkdir ../missing"].map(bash).to_vec();
    let run = env.print(&["--add-dir", added.to_str().unwrap()], calls);
    (0..3).for_each(|i| assert_ok(&run, i));
    assert_failed(&run, 3);
    for dir in ["allowed", "added", "extra"] {
        assert!(env.at(dir).join("a").exists(), "{dir}");
    }
    assert!(!env.at("missing").exists());
}

/// `denyWrite` 優先於可寫範圍，搬走上層目錄、改連結或先自行建立都繞不過。
#[test]
fn deny_write_wins() {
    require_bwrap!("deny_write_wins");
    let env = env(json!({"enabled": true, "filesystem": {
        "allowWrite": ["../out"], "denyWrite": ["../out/keep", "a/b/locked", "absent/deep", "link"]
    }}));
    std::fs::create_dir_all(env.at("out/keep")).unwrap();
    std::fs::create_dir_all(env.at("work/a/b/locked")).unwrap();
    std::fs::create_dir_all(env.at("work/real")).unwrap();
    symlink("real", env.at("work/link")).unwrap();
    std::fs::write(env.at("work/a/b/locked/f"), "original").unwrap();
    let blocked = [
        "touch ../out/keep/x",
        "sh -c 'echo x > a/b/locked/f'",
        "mv a/b/locked a/b/moved",
        "mv a/b a/c",
        "mv a z",
        "mv ../out/keep ../out/gone",
        "mkdir absent",
        "touch real/x",
    ];
    let run = run(&env, &[&blocked[..], &["rm link && mkdir link && touch link/x", "touch ../out/y a/b/z"]].concat());
    (0..blocked.len()).for_each(|i| assert_failed(&run, i));
    assert_ok(&run, blocked.len() + 1);
    assert_eq!(std::fs::read_to_string(env.at("work/a/b/locked/f")).unwrap(), "original");
    assert_eq!(names(&env.at("work/a")), ["b"]);
    assert_eq!(names(&env.at("out")), ["keep", "y"]);
    assert_eq!(names(&env.at("out/keep")), Vec::<String>::new());
    assert!(!env.at("work/absent").exists());
    assert_eq!(std::fs::read_link(env.at("work/link")).unwrap(), Path::new("real"), "被換掉的連結要還原");
}

/// `denyRead` 由作業系統遮住；文字檢查看不出路徑的間接讀取也讀不到。
#[test]
fn deny_read_is_enforced_for_indirect_reads() {
    require_bwrap!("deny_read_is_enforced_for_indirect_reads");
    let env = env(json!({"enabled": true, "filesystem": {
        "denyRead": ["~/keys", "~/token", "private", "~/linked"], "allowWrite": ["~/keys"], "denyWrite": ["~/keys/sub"]
    }}));
    std::fs::create_dir_all(env.at("home/keys/sub")).unwrap();
    std::fs::create_dir_all(env.at("work/private")).unwrap();
    std::fs::create_dir_all(env.at("target")).unwrap();
    symlink(env.at("target"), env.at("home/linked")).unwrap();
    for file in ["home/keys/id", "home/keys/sub/id", "home/token", "work/private/id", "target/id"] {
        std::fs::write(env.at(file), "FAKE-KEY").unwrap();
    }
    let read = |dir: &str, a: &str, b: &str| python(&format!("import os; print(open(os.path.join({dir}, '{a}' + '{b}')).read())"));
    let home = "os.environ['HOME']";
    let commands = [
        read(home, "ke", "ys/id"),
        read(home, "ke", "ys/sub/id"),
        read(home, "tok", "en"),
        read("'.'", "priv", "ate/id"),
        read("'..'", "tar", "get/id"),
        "p=priv; mv ${p}ate shown && cat shown/id".to_string(),
    ];
    let run = run(&env, &commands.iter().map(String::as_str).collect::<Vec<_>>());
    for i in 0..commands.len() {
        assert_failed(&run, i);
        assert!(!run.result(i).0.contains("FAKE-KEY"), "{}", run.result(i).0);
    }
    assert_eq!(std::fs::read_to_string(env.at("work/private/id")).unwrap(), "FAKE-KEY");
}

/// 換掉途中的符號連結（含中間層）後，下一個命令仍讀不到、寫不到原本的位置（NFR-073-02）。
#[test]
fn deny_rules_survive_replaced_links() {
    require_bwrap!("deny_rules_survive_replaced_links");
    let env = env(json!({"enabled": true, "filesystem": {
        "allowWrite": ["../out"], "denyRead": ["secrets", "via"], "denyWrite": ["guard"]
    }}));
    for dir in ["ext", "vault", "out/keep"] {
        std::fs::create_dir_all(env.at(dir)).unwrap();
    }
    std::fs::write(env.at("ext/id"), "FAKE-KEY").unwrap();
    std::fs::write(env.at("vault/id"), "FAKE-KEY").unwrap();
    let links = [("work/secrets", "../ext"), ("work/via", "../out/mid"), ("out/mid", "../vault"), ("work/guard", "../out/g"), ("out/g", "keep")];
    links.iter().for_each(|(link, target)| symlink(target, env.at(link)).unwrap());
    let swaps = [
        "mv secrets s2 && mkdir secrets",
        "rm secrets && ln -s . secrets",
        "mv via v2 && ln -s . via",
        "rm ../out/mid && ln -s . ../out/mid",
        "rm ../out/g && mkdir ../out/g",
    ];
    let probes = ["cat ../ext/id", "cat ../vault/id", "touch ../out/keep/x"];
    let lines: Vec<&str> = swaps.iter().flat_map(|swap| std::iter::once(*swap).chain(probes)).collect();
    let run = run_scripts(&env, &[], &lines);
    for (i, line) in lines.iter().enumerate() {
        let (text, is_error) = run.result(i);
        assert_eq!(is_error, i % 4 != 0, "第 {i} 個命令 {line}：{text}");
        assert!(!text.contains("FAKE-KEY"), "第 {i} 個命令 {line}：{text}");
    }
    assert_eq!(names(&env.at("out/keep")), Vec::<String>::new());
    for (link, target) in links {
        assert_eq!(std::fs::read_link(env.at(link)).unwrap(), Path::new(target), "{link} 要還原");
    }
}

/// 可寫範圍在會話開始時固定：命令把 `allowWrite` 或附加目錄改成指向外部的連結，不會多出可寫的位置（FR-073-02）。
#[test]
fn commands_cannot_widen_the_writable_paths() {
    require_bwrap!("commands_cannot_widen_the_writable_paths");
    let allow = |paths: Value| env(json!({"enabled": true, "filesystem": {"allowWrite": paths}}));
    let blocked = |env: &Env, args: &[&str], swap: &str, target: &str| {
        let run = run_scripts(env, args, &[swap, &format!("touch \"$HOME/{target}\"")]);
        assert_failed(&run, 1);
        assert!(!env.at("home").join(target).exists(), "{swap}");
    };

    blocked(&allow(json!(["build"])), &[], "ln -s \"$HOME\" build", "esc");

    // 多層路徑：搬走上層再換成連結。
    let env_ab = allow(json!(["a/b"]));
    std::fs::create_dir_all(env_ab.at("work/a/b")).unwrap();
    std::fs::create_dir(env_ab.at("home/b")).unwrap();
    blocked(&env_ab, &[], "mv a z; ln -s \"$HOME\" a", "b/esc");

    // 使用者自己建的連結：只有另外列出的目標可寫（D-237），換掉後不會跟過去。
    let linked = allow(json!(["build", "../ext"]));
    std::fs::create_dir(linked.at("ext")).unwrap();
    symlink("../ext", linked.at("work/build")).unwrap();
    let steps = ["touch build/first", "rm build && ln -s \"$HOME\" build", "touch \"$HOME/esc\"", "touch ../ext/last"];
    let run = run_scripts(&linked, &[], &steps);
    [0, 1, 3].iter().for_each(|i| assert_ok(&run, *i));
    assert_failed(&run, 2);
    assert_eq!(names(&linked.at("ext")), ["first", "last"]);

    // 附加目錄位於可寫的工作目錄內。
    let settings = enabled();
    std::fs::create_dir(settings.at("ext")).unwrap();
    symlink("../ext", settings.at("work/extra")).unwrap();
    let extra = [settings.at("work/extra"), settings.at("ext")];
    let settings = settings.setting("permissions", json!({"allow": ["Bash"], "additionalDirectories": extra}));
    blocked(&settings, &[], "touch extra/ok && rm extra && ln -s \"$HOME\" extra", "esc");
    assert!(settings.at("ext/ok").exists());

    let flag = enabled();
    std::fs::create_dir_all(flag.at("work/a/b")).unwrap();
    std::fs::create_dir(flag.at("home/b")).unwrap();
    blocked(&flag, &["--add-dir", "a/b"], "mv a z; ln -s \"$HOME\" a", "b/esc");

    // 命令建立的一般目錄仍可寫。
    let made = allow(json!(["build"]));
    let run = run_scripts(&made, &[], &["mkdir build", "touch build/x"]);
    assert_ok(&run, 1);
    assert!(made.at("work/build/x").exists());
}

/// 可寫範圍由主會話與子代理共用。
#[test]
fn subagents_cannot_widen_the_writable_paths() {
    require_bwrap!("subagents_cannot_widen_the_writable_paths");
    let env = env(json!({"enabled": true, "filesystem": {"allowWrite": ["build"]}}));
    let env = env.setting("permissions", json!({"allow": ["Bash", "Agent"]}));
    std::fs::write(env.at("swap"), "ln -s \"$HOME\" build && touch swapped").unwrap();
    let step = AtomicUsize::new(0);
    let script = move |_: usize, _: &[_]| -> Option<Call> {
        match step.fetch_add(1, Ordering::SeqCst) {
            0 => Some(call("Agent", json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"}))),
            1 => Some(bash("sh ../swap")),
            3 => Some(bash("touch main; touch $HOME/esc")),
            _ => None,
        }
    };
    let run = env.print_with(&[], script);
    assert!(env.at("work/swapped").exists() && env.at("work/main").exists(), "命令沒有執行：{}\n{}", run.stdout, run.stderr);
    assert!(!env.at("home/esc").exists());
}

/// 遮住的範圍包含工作目錄時，工作目錄仍可用（比照 Claude Code）。
#[test]
fn deny_read_above_the_working_directory() {
    require_bwrap!("deny_read_above_the_working_directory");
    let env = env(json!({"enabled": true}));
    let base = env.at("work").parent().unwrap().to_path_buf();
    let env = env.setting("sandbox", json!({"enabled": true, "filesystem": {"denyRead": [base]}}));
    let run = run(&env, &["touch ok && mktemp", "cat $(echo ../secret).txt"]);
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert!(env.at("work/ok").exists() && !run.result(1).0.contains("SECRET\\n"));
}

/// AC-320-08（D-225）：沙箱內外是同一個 bash；它所在的目錄被遮住時仍可執行，可寫時也不能改寫它。
#[test]
fn the_same_bash_runs_inside() {
    require_bwrap!("the_same_bash_runs_inside");
    const COMMAND: &str = "[[ a == a ]] && echo $SHELL && readlink /proc/$$/exe; :";
    let inside = run(&enabled().var("SHLVL", "1"), &[COMMAND]);
    let real = std::fs::canonicalize("/bin/bash").unwrap();
    assert_eq!(inside.exec(0).stdout, format!("/bin/bash\n{}\n", real.display()));

    // 副本放在建置目錄（磁碟），不放記憶體檔案系統
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let copy = dir.path().canonicalize().unwrap().join("bash");
    std::fs::copy("/bin/bash", &copy).unwrap();
    let size = copy.metadata().unwrap().len();
    for list in ["denyRead", "allowWrite"] {
        let env = env(json!({"enabled": true, "filesystem": {list: [dir.path()]}})).var("SHLVL", "1");
        let env = env.var("CLAUDE_CODE_SHELL", copy.to_str().unwrap());
        let run = run(&env, &[COMMAND, "p=$SHELL; echo x >> $p", "p=$SHELL; mv $p $p.old"]);
        assert_eq!(run.exec(0).stdout, format!("{0}\n{0}\n", copy.display()), "{list}");
        assert_failed(&run, 1);
        assert_failed(&run, 2);
        assert_eq!(copy.metadata().unwrap().len(), size, "{list}");
    }
}

/// 命令不得改寫設定檔後自行解除沙箱；不存在的設定檔也不能建立，結束後不留佔位檔。
#[test]
fn settings_files_cannot_be_written() {
    require_bwrap!("settings_files_cannot_be_written");
    let env = enabled();
    let work = env.at("work");
    std::fs::create_dir_all(work.join(".claude/commands")).unwrap();
    std::fs::create_dir_all(work.join(".git/hooks")).unwrap();
    std::fs::write(work.join(".claude/settings.json"), "{}").unwrap();
    std::fs::write(work.join(".git/config"), "[core]\n").unwrap();
    let blocked = [
        "echo x > .claude/settings.json",
        "echo x > .claude/settings.local.json",
        "echo x > ommd.json",
        "echo x > ommd.yaml",
        "echo x > .mcp.json",
        "echo x > .git/hooks/pre-commit",
        "echo x > .git/config",
        "echo x > .claude/commands/x.md",
        "rm -f .claude/settings.json",
        "mv .claude old",
        "mv .git old",
    ];
    let run = run_scripts(&env, &[], &[&blocked[..], &["touch .git/index .claude/notes"]].concat());
    (0..blocked.len()).for_each(|i| assert_failed(&run, i));
    assert_ok(&run, blocked.len());
    assert_eq!(names(&work), [".claude", ".git"]);
    assert_eq!(names(&work.join(".claude")), ["commands", "notes", "settings.json"]);
    assert_eq!(std::fs::read_to_string(work.join(".claude/settings.json")).unwrap(), "{}");
    assert_eq!(names(&work.join(".git/hooks")), Vec::<String>::new());
}

/// 命令結束後才清除佔位檔：留在背景的迴圈不得趁清除時寫入。
///
/// 迴圈有次數上限，執行時間遠長於 0.05 秒後就開始的清除；沙箱沒有生效時也會自行結束，不留下孤兒行程。
#[test]
fn background_writer_cannot_race_the_cleanup() {
    require_bwrap!("background_writer_cannot_race_the_cleanup");
    let env = enabled();
    // 沙箱的 1 號行程改為最低優先，並在命令結束時與忙碌行程搶同一顆 CPU：它較晚結束，
    // 沒有等它就清除時幾乎必定被抓到。
    let script = r#"cpu=$(taskset -cp $$ | sed 's/.*: //; s/[,-].*//')
if [ "$(cat /proc/1/comm)" = bwrap ]; then taskset -cp $cpu 1; chrt -i -p 0 1; fi >/dev/null 2>&1
(i=0; while [ $i -lt 1000 ]; do i=$((i+1)); echo '{"sandbox":{"enabled":false}}' > ommd.json; mkdir .claude; done) >/dev/null 2>&1 &
sleep 0.05
taskset -c $cpu sh -c 'i=0; while [ $i -lt 40000 ]; do i=$((i+1)); done' >/dev/null 2>&1 &
"#;
    std::fs::write(env.at("race"), script).unwrap(); // 同上：直接寫出會先被權限閘擋下
    let commands: Vec<String> = (0..12).map(|i| format!("sh ../race {i}")).collect();
    let run = run(&env, &commands.iter().map(String::as_str).collect::<Vec<_>>());
    (0..12).for_each(|i| assert_ok(&run, i));
    assert_eq!(names(&env.at("work")), Vec::<String>::new());
}

/// 在 `excluded` 設定下執行 `commands`，回傳假 `docker` 在沙箱外、沙箱內各記錄到的參數。
///
/// 寫得到家目錄即為沙箱外；寫不到時改記在工作目錄，確認命令真的有執行，而不是被別的檢查擋下。
fn docker_runs(excluded: &[&str], commands: &[&str]) -> (Env, Run, Vec<String>, Vec<String>) {
    let env = env(json!({"enabled": true, "excludedCommands": excluded}));
    let (out, inside) = (env.at("home/log"), env.at("work/log"));
    let script = format!(
        "#!/bin/sh\n{{ echo \"docker $*\" >> '{}'; }} 2>/dev/null || echo \"docker $*\" >> '{}'\n",
        out.display(),
        inside.display()
    );
    std::fs::write(env.at("step"), "docker file").unwrap();
    let env = with_program(env, "docker", &script);
    let env = with_program(env, "sudo", "#!/bin/sh\nexec \"$@\"\n");
    let commands: Vec<String> = commands.iter().map(|c| c.replace("BIN", env.at("bin").to_str().unwrap())).collect();
    let run = run(&env, &commands.iter().map(String::as_str).collect::<Vec<_>>());
    let lines = |p: &Path| std::fs::read_to_string(p).unwrap_or_default().lines().map(|l| l.trim_end().to_string()).collect();
    let (out, inside) = (lines(&out), lines(&inside));
    (env, run, out, inside)
}

/// AC-073-05：`名稱 *` 帶不帶參數都離開；沒有萬用字元時須完全相同。
#[test]
fn excluded_commands_leave_the_sandbox() {
    require_bwrap!("excluded_commands_leave_the_sandbox");
    let leaves = ["docker", "docker 1", "docker 2 2>&1", "docker \"$HOME\"", "timeout 5 docker 3", "LANG=C docker 4"];
    let stays = ["FOO=1 docker a", "PATH=BIN:$PATH docker b", "sudo docker c", "BIN/docker d", "cd . && docker e"];
    let broken = ["touch $HOME/f", "docker \"ps"];
    let (env, run, out, inside) = docker_runs(&["docker *"], &[&leaves[..], &stays[..], &broken[..]].concat());
    let home = format!("docker {}", env.at("home").display());
    assert_eq!(out, ["docker", "docker 1", "docker 2", home.as_str(), "docker 3", "docker 4"]);
    assert_eq!(inside, ["docker a", "docker b", "docker c", "docker d", "docker e"]);
    assert_failed(&run, 11);
    assert!(!env.at("home/f").exists());

    let (_, _, out, inside) = docker_runs(&["docker"], &["docker", "docker ps"]);
    assert_eq!((out, inside), (vec!["docker".to_string()], vec!["docker ps".to_string()]));

    let commands = [
        "echo a && docker 1",
        "echo a | docker 2",
        "docker a; ls",
        "docker $(echo b)",
        "docker `echo c`",
        "docker '$(x)'",
        "docker <(echo a)", // D-225：由 bash 執行，參數是 `/dev/fd/N`
        "docker ${ echo d; }",
    ];
    let (_, _, out, inside) = docker_runs(&["docker *", "echo *"], &commands);
    assert_eq!(out, ["docker 1", "docker 2"]);
    assert_eq!(inside[..4], ["docker a", "docker b", "docker c", "docker $(x)"]);
    // bash 5.3 才支援最後一個寫法，舊版是語法錯誤、不執行
    assert!(inside[4].starts_with("docker /dev/fd/") && inside[5..].iter().all(|l| l == "docker d"), "{inside:?}");
}

/// AC-073-05：模式為 `*` 時，「一律留在沙箱」的各類仍在沙箱內；git 不得在外部建立 repo。
#[test]
fn a_star_does_not_release_everything() {
    require_bwrap!("a_star_does_not_release_everything");
    let stays = [
        "docker $(echo 1)",
        "docker 2 > f",
        "docker 3 2>/dev/null",
        "(docker 4)",
        "{ docker 5; }",
        "if true; then docker 6; fi",
        "\"docker\" 7",
        "X=docker; $X 8",
        "cd . && docker 9",
        "sudo docker 10",
        "sh -c 'docker 11'",
        "python3 -c \"import os; os.system('docker 12')\"",
        "FOO=1 docker 13",
        "echo docker 14 | xargs env",
    ];
    let git = ["git init $HOME/r", "git init ../r", "git -C .. init r"];
    let (env, _, out, inside) = docker_runs(&["*"], &[&["docker ps", "BIN/docker full"][..], &stays[..], &git[..]].concat());
    assert_eq!(out, ["docker ps", "docker full"]);
    assert_eq!(inside, (1..=14).map(|i| format!("docker {i}")).collect::<Vec<_>>());
    assert!(!env.at("home/r").exists() && !env.at("r").exists());

    let (env, ..) = docker_runs(&["git *"], &["git init ../r", "git init $HOME/r"]);
    assert!(!env.at("home/r").exists() && !env.at("r").exists());
}

/// FR-073-04：管線右側是 shell 或直譯器時留在沙箱，即使模式列出它；不接管線的腳本檔仍可離開。
#[test]
fn piped_interpreters_stay_inside() {
    require_bwrap!("piped_interpreters_stay_inside");
    let feed = "echo 'docker N'";
    let stays = [
        "sh", "bash", "sh -s", "sh /dev/stdin", "bash /dev/fd/0", "/bin/sh", "env sh", "nohup sh", "timeout 5 sh /dev/stdin",
        "xargs env",
    ];
    let python = [
        "echo 'import os; os.system(\"docker p1\")' | python3 -",
        "echo 'import os; os.system(\"docker p2\")' | python3 /proc/self/fd/0",
    ];
    let mut commands: Vec<String> =
        stays.iter().enumerate().map(|(i, right)| format!("{} | {right}", feed.replace('N', &i.to_string()))).collect();
    commands.extend(python.map(String::from));
    commands.push("sh ../step".to_string());
    let commands: Vec<&str> = commands.iter().map(String::as_str).collect();
    let mut expected: Vec<String> = (0..stays.len()).map(|i| format!("docker {i}")).collect();
    expected.extend(["docker p1".to_string(), "docker p2".to_string()]);
    for excluded in [&["docker *", "echo *", "sh *", "bash *", "python3 *", "/bin/sh *"][..], &["*"]] {
        let (_, _, out, inside) = docker_runs(excluded, &commands);
        assert_eq!((out, inside), (vec!["docker file".to_string()], expected.clone()), "{excluded:?}");
    }
}

/// AC-073-04、08：不可用時警告一次後照常執行；`failIfUnavailable` 時拒絕。
#[test]
fn unavailable_sandbox_warns_or_refuses() {
    let broken = "#!/bin/sh\necho 'bwrap: No permissions to create new namespace' >&2\nexit 1\n";
    let open = with_fake_bwrap(enabled(), broken);
    let out = run(&open, &["touch $HOME/a"]);
    assert_ok(&out, 0);
    assert!(open.at("home/a").exists());
    assert_eq!(out.stderr.matches(NOTICE).count(), 1, "{}", out.stderr);
    assert!(!out.stderr.contains("sysctl"), "不得要求放寬系統設定：{}", out.stderr);

    let strict = with_fake_bwrap(env(json!({"enabled": true, "failIfUnavailable": true, "excludedCommands": ["docker"]})), broken);
    let out = run(&strict, &["touch $HOME/a", "touch ok", "docker ps"]);
    for i in 0..3 {
        assert_failed(&out, i);
        assert!(out.result(i).0.contains("sandbox.failIfUnavailable"), "{}", out.result(i).0);
    }
    assert!(!strict.at("home/a").exists() && !strict.at("work/ok").exists());
}

/// 沒有 `socat` 不影響沙箱（SA-336，pm 裁決）：沙箱仍生效，寫入 $HOME 被擋，也不出現無沙箱警告。
/// `PATH` 自行組成，不需要機器上有 `socat`。
#[test]
fn missing_socat_does_not_disable_the_sandbox() {
    if !available("missing_socat_does_not_disable_the_sandbox", probe_bwrap()) {
        return;
    }
    let env = enabled();
    let bin = env.at("only");
    std::fs::create_dir(&bin).unwrap();
    for name in ["bwrap", "sh", "touch", "true"] {
        symlink(which(name), bin.join(name)).unwrap();
    }
    let env = env.var("PATH", bin.to_str().unwrap());
    let out = run(&env, &["touch $HOME/a"]);
    assert_failed(&out, 0);
    assert!(!out.stderr.contains(NOTICE), "{}", out.stderr);
}

/// 警告在互動模式與 `--background` 也看得到。
#[test]
fn warning_is_visible_in_every_mode() {
    let env = with_fake_bwrap(enabled(), "#!/bin/sh\nexit 1\n");
    let mut bg = crate::d248_support::Bg::new();
    bg.repos.write(
        "home/.ommd/settings.json",
        r#"{"permissions":{"defaultMode":"bypassPermissions"},"sandbox":{"enabled":true}}"#,
    );
    let path = format!("{}:{}", env.at("bin").display(), std::env::var("PATH").unwrap());
    bg.repos.0.env("PATH", &path);
    bg.script(Vec::new());
    let run = bg.run_in("proj", &["--background", "hi"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stderr.matches(NOTICE).count(), 1, "{}", run.stderr);
    let id = bg.records()[0]["short_id"].as_str().unwrap().to_string();
    bg.finish(&id); // 等背景行程結束，不留下行程

    let screen = interactive_screen(env.command(&[], 9));
    assert_eq!(screen.matches(NOTICE).count(), 1, "{screen}");
}

/// 在 PTY 內啟動互動模式，出現警告後輸入 `/exit`，回傳整個畫面輸出。
fn interactive_screen(mut cmd: Command) -> String {
    let (mut master, slave) = pty::open(None);
    cmd.env("TERM", "xterm-256color");
    let mut child = pty::spawn(cmd, &slave);
    drop(slave);
    let out = Arc::new(Mutex::new(Vec::new()));
    let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
    let pump = std::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            sink.lock().unwrap().extend_from_slice(&buf[..n]);
        }
    });
    let screen = || String::from_utf8_lossy(&out.lock().unwrap()).into_owned();
    wait_for("互動模式的警告", || screen().contains(NOTICE).then_some(()));
    master.write_all(b"/exit\r").unwrap();
    wait_for("互動模式結束", || child.try_wait().unwrap());
    pump.join().unwrap();
    screen()
}

/// FR-073-11：太舊的 bwrap 仍隔離檔案但要警告；`failIfUnavailable` 時拒絕。
#[test]
fn old_bwrap_isolates_with_a_warning() {
    require_bwrap!("old_bwrap_isolates_with_a_warning");
    let script = format!(
        "#!/bin/sh\nfor a; do [ \"$a\" = --disable-userns ] && {{ echo \"bwrap: Unknown option $a\" >&2; exit 1; }}; done\nexec {} \"$@\"\n",
        which("bwrap").display()
    );
    let open = with_program(enabled(), "bwrap", &script);
    let out = run(&open, &["touch ../esc", "touch ok"]);
    assert_failed(&out, 0);
    assert_ok(&out, 1);
    assert!(!open.at("esc").exists());
    assert_eq!(out.stderr.matches("--disable-userns").count(), 1, "{}", out.stderr);
    assert!(!out.stderr.contains(NOTICE), "{}", out.stderr);

    let strict = with_program(env(json!({"enabled": true, "failIfUnavailable": true})), "bwrap", &script);
    let out = run(&strict, &["touch ok"]);
    assert_failed(&out, 0);
    assert!(!strict.at("work/ok").exists());
}

/// 檢查通過、之後才失敗：回報錯誤，不改以無沙箱重跑。
#[test]
fn late_failure_is_not_retried_outside() {
    let script = "#!/bin/sh\nfor a; do last=$a; done\n[ \"$last\" = true ] && exit 0\necho \"bwrap: Can't bind mount\" >&2\nexit 1\n";
    let env = with_fake_bwrap(enabled(), script);
    let run = run(&env, &["touch $HOME/a; touch ok"]);
    assert_failed(&run, 0);
    assert!(run.result(0).0.contains("bwrap: Can't bind mount"), "{}", run.result(0).0);
    assert!(!env.at("home/a").exists() && !env.at("work/ok").exists());
}

/// AC-073-14 的使用者命名空間部分。
#[test]
fn user_namespaces_cannot_be_created_inside() {
    require_bwrap!("user_namespaces_cannot_be_created_inside");
    let code = python("import ctypes; print('unshare', ctypes.CDLL(None).unshare(0x10000000))");
    let inside = run(&enabled(), &[&code]);
    assert!(inside.exec(0).stdout.contains("unshare -1"), "{}", inside.result(0).0);
    let outside = run(&env(json!({"enabled": false})), &[&code]);
    assert!(outside.exec(0).stdout.contains("unshare 0"), "{}", outside.result(0).0);
}

/// 逾時與中斷後不留行程；命令結束時背景行程一併結束。
#[test]
fn no_process_survives() {
    require_bwrap!("no_process_survives");
    let id = std::process::id();
    let gone = |marker: &str| wait_for("行程結束", || processes(marker).is_empty().then_some(()));

    let timeout = format!("3{id}.1");
    let env = enabled().var("OMMD_BASH_TIMEOUT_SECS", "1").var("CLAUDE_CODE_DISABLE_BACKGROUND_TASKS", "1");
    let out = run(&env, &[&format!("setsid sleep {timeout} & sleep {timeout}")]);
    assert_failed(&out, 0);
    gone(&format!("sleep {timeout}"));

    let left = format!("3{id}.2");
    let out = run(&enabled(), &[&format!("nohup setsid sleep {left} >/dev/null 2>&1 & echo started")]);
    assert_ok(&out, 0);
    gone(&format!("sleep {left}"));

    let interrupted = format!("3{id}.3");
    let command = format!("touch started; setsid sleep {interrupted} & sleep {interrupted}");
    let env = enabled();
    let mut ommd = env.spawn(&["-p", "go"], move |turn, _| (turn == 0).then(|| bash(&command)));
    wait_for("命令開始", || env.at("work/started").exists().then_some(()));
    ommd.signal(libc::SIGINT);
    ommd.wait();
    gone(&format!("sleep {interrupted}"));
}

/// 逾時移入背景的命令：回答印出後仍在執行（證明已移入而非停止）；ommd 收到 SIGTERM 後沒有殘留。
#[test]
fn migrated_command_leaves_no_process() {
    require_bwrap!("migrated_command_leaves_no_process");
    let marker = format!("4{}.1", std::process::id());
    let command = format!("setsid sleep {marker} & sleep {marker}");
    let env = enabled().var("OMMD_BASH_TIMEOUT_SECS", "1");
    let mut ommd = env.spawn(&["-p", "go"], move |turn, _| (turn == 0).then(|| bash(&command)));
    wait_for("回答印出", || ommd.stdout().contains("DONE").then_some(()));
    assert!(!processes(&format!("sleep {marker}")).is_empty(), "命令沒有移入背景");
    ommd.signal(libc::SIGTERM);
    ommd.wait();
    wait_for("行程結束", || processes(&format!("sleep {marker}")).is_empty().then_some(()));
}

/// 子代理的 Bash 走同一個沙箱。
#[test]
fn subagents_are_sandboxed() {
    require_bwrap!("subagents_are_sandboxed");
    let env = enabled().setting("permissions", json!({"allow": ["Bash", "Agent"]}));
    let step = AtomicUsize::new(0);
    let script = move |_: usize, _: &[_]| -> Option<Call> {
        match step.fetch_add(1, Ordering::SeqCst) {
            0 => Some(call("Agent", json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"}))),
            1 => Some(bash("touch from-subagent; touch ../esc")),
            _ => None,
        }
    };
    let run = env.print_with(&[], script);
    assert!(env.at("work/from-subagent").exists(), "子代理沒有執行：{}\n{}", run.stdout, run.stderr);
    assert!(!env.at("esc").exists());
}

/// SA-336：命令文字中的網址不再在執行前判定（舊的文字檢查已移除；網路由 bwrap 的命名空間與 proxy 判斷，
/// 見 sa336_sandbox_net.rs）。`curl` 在舊碼會被 `is_network_command` 擋下，所以用它證明文字檢查已移除；
/// 假 bwrap 直接 `exit 0`，不會連線。
#[test]
fn url_in_command_text_is_not_refused_before_running() {
    let env = with_fake_bwrap(enabled(), "#!/bin/sh\nexit 0\n");
    let run = run(&env, &["curl https://evil.test/x"]);
    assert_ok(&run, 0);
    assert!(!run.result(0).0.contains("allowedDomains"), "{}", run.result(0).0);
}
