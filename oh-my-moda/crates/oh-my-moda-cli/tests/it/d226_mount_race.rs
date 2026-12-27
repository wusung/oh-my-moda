//! D-226（REQ-073 FR-073-21、23）：檢查路徑之後、`bwrap` 掛載之前，另一個會話換掉目錄時不執行命令。
//!
//! 換掉的時間點以 PATH 中的 `bwrap` 包裝程式製造。被換掉的位置不限於本命令的可寫範圍內：
//! 另一個會話的可寫範圍可能涵蓋本會話的目錄。跳過條件同 `d226_sandbox_links`。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
mod sa314_support;

use sa314_support::{bash, Env, Run};
use serde_json::{json, Value};
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::process::Command;

fn has_sandbox(test: &str) -> bool {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    let bwrap = Command::new("bwrap").args(PROBE).output().is_ok_and(|out| out.status.success());
    let socat = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).any(|dir| dir.join("socat").is_file());
    if !(bwrap && socat) {
        assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "bwrap 或 socat 無法使用");
        let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：bwrap 或 socat 無法使用");
    }
    bwrap && socat
}

/// 設定中的 `@` 代表測試的暫存目錄。
fn env(filesystem: Value, additional: Value) -> Env {
    let env = Env::new();
    let fill = |value: Value| -> Value { serde_json::from_str(&value.to_string().replace('@', env.at("").to_str().unwrap().trim_end_matches('/'))).unwrap() };
    let (filesystem, additional) = (fill(filesystem), fill(additional));
    env.setting("sandbox", json!({"enabled": true, "failIfUnavailable": true, "filesystem": filesystem}))
        .setting("permissions", json!({"allow": ["Bash"], "additionalDirectories": additional}))
}

/// 放進腳本再執行，路徑才不會先被權限檢查擋下。
fn run(env: &Env, line: &str) -> Run {
    let script = env.at("step");
    std::fs::write(&script, line.replace('@', env.at("").to_str().unwrap().trim_end_matches('/'))).unwrap();
    env.print(&[], vec![bash(&format!("sh '{}'", script.display()))])
}

/// 在暫存目錄執行 `script` 建立起始內容。`outside` 含有 ommd 會掛載的所有設定檔，`bwrap` 不會因缺檔而碰巧失敗。
fn prepare(env: &Env, script: &str) {
    const FILES: &str = "for d in outside outside/work; do mkdir -p $d/.claude; for f in .claude/settings.json .claude/settings.local.json \
        .claude/settings.yaml .claude/settings.yml .mcp.json ommd.json ommd.yaml ommd.yml file; do echo '{}' > $d/$f; done; done";
    let status = Command::new("sh").arg("-ec").arg(format!("{FILES}\n{script}")).current_dir(env.at("")).status().unwrap();
    assert!(status.success(), "{script}");
}

/// 掛載前才執行 `swap`（在暫存目錄下）。
fn swap_before_mounting(env: Env, swap: &str) -> Env {
    let (base, path) = (env.at(""), std::env::var("PATH").unwrap());
    let shim = env.at("bin/bwrap");
    std::fs::create_dir(env.at("bin")).unwrap();
    let text = format!(
        "#!/bin/sh\nPATH='{path}'\ncase \"$*\" in *--info-fd*) (cd '{}' && {swap} && touch swapped) || exit 9;; esac\nexec bwrap \"$@\"\n",
        base.display()
    );
    std::fs::write(&shim, text).unwrap();
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{path}", env.at("bin").display());
    env.var("PATH", &path)
}

struct Case {
    what: &'static str,
    filesystem: Value,
    additional: Value,
    prepare: &'static str,
    swap: &'static str,
    /// 命令；`@` 代表暫存目錄。沒有擋下時會印出 `LEAKED`。
    command: &'static str,
}

/// 每一例分開判定，失敗時一次列出全部。
fn assert_refused(cases: Vec<Case>) {
    let mut failures = Vec::new();
    for case in cases {
        let env = env(case.filesystem, case.additional);
        prepare(&env, case.prepare);
        let env = swap_before_mounting(env, case.swap);
        let run = run(&env, case.command);
        assert!(env.at("swapped").exists(), "{}：沒有換掉：{}", case.what, run.result(0).0);
        let (text, is_error) = run.result(0);
        let written = env.at("outside/pwn").exists() || env.at("outside/work/pwn").exists() || std::fs::read(env.at("outside/file")).unwrap() != b"{}\n";
        if written || text.contains("LEAKED") || !is_error || !text.contains("在建立沙箱時被換掉，命令未執行") {
            failures.push(format!("{}：外部被寫入＝{written}：{text}", case.what));
        }
    }
    assert!(failures.is_empty(), "{} 例失敗\n{}", failures.len(), failures.join("\n"));
}

/// 本命令最外層的可寫位置：沒有其他掛載固定它們。
#[test]
fn outermost_writable_paths() {
    if !has_sandbox("outermost_writable_paths") {
        return;
    }
    const WRITE: &str = "touch @/outside/pwn @/outside/work/pwn && echo LEAKED";
    let case = |what, filesystem, additional, prepare, swap| Case { what, filesystem, additional, prepare, swap, command: WRITE };
    assert_refused(vec![
        case("工作目錄", json!({}), json!([]), "", "mv work old && ln -s outside work"),
        case("工作目錄的上層", json!({}), json!([]), "mkdir outer; mv work outer; ln -s outer/work work", "mv outer old && ln -s outside outer"),
        case("allowWrite 目錄", json!({"allowWrite": ["@/ext"]}), json!([]), "mkdir ext", "mv ext old && ln -s outside ext"),
        case("附加目錄", json!({}), json!(["@/ext"]), "mkdir ext", "mv ext old && ln -s outside ext"),
        Case {
            what: "allowWrite 檔案",
            filesystem: json!({"allowWrite": ["@/ext"]}),
            additional: json!([]),
            prepare: "touch ext",
            swap: "mv ext old && ln -s outside/file ext",
            command: "echo x > @/outside/file && echo LEAKED",
        },
    ]);
}

/// `denyRead` 的遮蓋落到別處時，原本的內容會變成可讀。
#[test]
fn hidden_and_visible_paths() {
    if !has_sandbox("hidden_and_visible_paths") {
        return;
    }
    let hide = |what, path: &str, prepare, swap, command| Case { what, filesystem: json!({"denyRead": [path]}), additional: json!([]), prepare, swap, command };
    const DIR: &str = "mkdir private empty; echo LEAKED > private/key";
    const SWAP: &str = "mv private old && ln -s empty private";
    const WORK_DIR: &str = "cd work; mkdir private empty; echo LEAKED > private/key";
    assert_refused(vec![
        hide("可寫範圍外的目錄", "@/private", DIR, SWAP, "cat @/old/key"),
        hide("可寫範圍外目錄的上層", "@/top/private", "mkdir -p top/private other/private; echo LEAKED > top/private/key", "mv top old && ln -s other top", "cat @/old/private/key"),
        hide("可寫範圍外的檔案", "@/key", "echo LEAKED > key; touch empty", "mv key old && ln -s empty key", "cat @/old"),
        hide("可寫範圍內的目錄", "@/work/private", WORK_DIR, "cd work && mv private old && ln -s empty private && cd ..", "cat @/work/old/key"),
        hide("可寫範圍內的檔案", "@/work/key", "cd work; echo LEAKED > key; touch empty", "cd work && mv key old && ln -s empty key && cd ..", "cat @/work/old"),
        // 沒有連結：換成另一個目錄，遮蓋同樣落空。
        hide("換成真正的目錄", "@/private", DIR, "mv private old && mkdir private", "cat @/old/key"),
        Case {
            what: "唯讀的工作目錄換成指向 denyRead 的連結",
            filesystem: json!({"denyWrite": ["@/work"], "denyRead": ["@/private"]}),
            additional: json!([]),
            prepare: DIR,
            swap: "mv work old && ln -s private work",
            command: "cat @/private/key",
        },
    ]);
}

/// 可寫範圍內的唯讀掛載落到別處時，命令能在原處換上自己的內容。
#[test]
fn read_only_paths_and_placeholders() {
    if !has_sandbox("read_only_paths_and_placeholders") {
        return;
    }
    let case = |what, filesystem, prepare, swap, command| Case { what, filesystem, additional: json!([]), prepare, swap, command };
    assert_refused(vec![
        case(
            "denyWrite 目錄",
            json!({"denyWrite": ["@/work/keep"]}),
            "mkdir work/keep work/other",
            "mv work/keep work/old && ln -s other work/keep",
            "cd @/work && rm keep && mkdir keep && touch keep/x && echo LEAKED",
        ),
        case(
            "設定檔",
            json!({}),
            "echo '{}' > work/ommd.json; touch work/other",
            "mv work/ommd.json work/old && ln -s other work/ommd.json",
            "cd @/work && rm ommd.json && echo '{ }' > ommd.json && echo LEAKED",
        ),
        case(
            "佔位檔",
            json!({}),
            "touch work/other",
            "mv work/ommd.json work/old && ln -s other work/ommd.json",
            "cd @/work && rm ommd.json && echo '{ }' > ommd.json && echo LEAKED",
        ),
        case(
            "佔位目錄",
            json!({}),
            "mkdir work/other",
            "mv work/.claude work/old && ln -s other work/.claude",
            "cd @/work && rm .claude && mkdir .claude && echo '{ }' > .claude/settings.json && echo LEAKED",
        ),
    ]);
}

/// 沒有人換掉路徑時照常執行；以改名存檔的設定檔也不算被換掉。
#[test]
fn ordinary_paths_still_run() {
    if !has_sandbox("ordinary_paths_still_run") {
        return;
    }
    let shm = tempfile::tempdir_in("/dev/shm").unwrap();
    let shm_write = format!("touch '{}/x' && echo RAN", shm.path().display());
    let cases = [
        ("一般檔案", json!({"allowWrite": ["@/ext"]}), "touch ext", "echo x > @/ext && echo RAN"),
        ("/dev/shm 下的目錄", json!({"allowWrite": [shm.path()]}), "", shm_write.as_str()),
        ("/", json!({"allowWrite": ["/"]}), "", "touch @/x && echo RAN"),
        ("/dev 與 /proc", json!({"allowWrite": ["/dev", "/proc"]}), "", "echo RAN"),
        ("空白與跳脫字元", json!({"allowWrite": ["@/a b/c\td\\e"]}), "mkdir -p 'a b/c\td\\e'", "touch \"@/a b/c\td\\\\e/x\" && echo RAN"),
        ("含空白的工作目錄", json!({}), "mkdir 'o p'; mv work 'o p'; ln -s 'o p/work' work", "touch x && echo RAN"),
        ("遮住 /dev/null", json!({"denyRead": ["/dev/null"]}), "", "echo RAN"),
    ];
    for (what, filesystem, script, command) in cases {
        let env = env(filesystem, json!([]));
        prepare(&env, script);
        let (text, is_error) = run(&env, command).result(0);
        assert!(!is_error && text.contains("RAN"), "{what}：{text}");
    }
    assert!(shm.path().join("x").exists());

    let env = env(json!({"allowWrite": ["@/ext"]}), json!([]));
    prepare(&env, "touch ext; echo '{}' > work/ommd.json");
    let save = "for f in ext work/ommd.json; do echo '{ }' > new && mv new $f; done";
    let env = swap_before_mounting(env, save);
    let (text, is_error) = run(&env, "echo x > @/ext && ! touch @/work/ommd.json && echo RAN").result(0);
    assert!(!is_error && text.contains("RAN"), "以改名存檔：{text}");
}

/// 對照：包裝程式沒有換掉任何東西時，命令照常執行。
#[test]
fn the_shim_itself_does_not_stop_commands() {
    if !has_sandbox("the_shim_itself_does_not_stop_commands") {
        return;
    }
    let env = env(json!({"allowWrite": ["@/link"]}), json!([]));
    prepare(&env, "mkdir ext");
    symlink("ext", env.at("link")).unwrap();
    let env = swap_before_mounting(env, "true");
    let (text, is_error) = run(&env, "touch @/link/x && echo RAN").result(0);
    assert!(!is_error && env.at("ext/x").exists(), "{text}");
}

/// 檢查之後，另一個行程不斷互換目錄，直到命令結束。命令可以被拒絕，但外部不得被寫入，遮住的內容不得外洩。
/// 每次檢查時都是原狀：檢查之前就被換掉的路徑，ommd 無從得知原本的內容。
#[test]
fn constant_exchanges_never_leak() {
    use std::sync::atomic::{AtomicBool, Ordering};
    if !has_sandbox("constant_exchanges_never_leak") {
        return;
    }
    /// 測試失敗時也要停止互換，否則 `scope` 會一直等下去。
    struct Stop<'a>(&'a AtomicBool);
    impl Drop for Stop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    let env = env(json!({"allowWrite": ["@/ext"], "denyRead": ["@/private"]}), json!([]));
    prepare(&env, "mkdir ext private empty; ln -s outside evil; echo LEAKED > private/key");
    let env = swap_before_mounting(env, "true"); // 只留下 `swapped`，作為開始互換的訊號
    let pairs = [("ext", "evil"), ("private", "empty")]
        .map(|(a, b)| [a, b].map(|name| std::ffi::CString::new(env.at(name).to_str().unwrap()).unwrap()));
    let exchange = || {
        for [a, b] in &pairs {
            // SAFETY: 兩個 C 字串在呼叫期間有效。
            let done = unsafe { libc::renameat2(libc::AT_FDCWD, a.as_ptr(), libc::AT_FDCWD, b.as_ptr(), libc::RENAME_EXCHANGE) };
            assert_eq!(done, 0, "{}", std::io::Error::last_os_error());
        }
    };
    let rounds = std::env::var("OMMD_TEST_RACE_ROUNDS").map_or(10, |n| n.parse().unwrap());
    for i in 0..rounds {
        let stop = AtomicBool::new(false);
        let run = std::thread::scope(|scope| {
            scope.spawn(|| {
                let mut swapped = false;
                while !stop.load(Ordering::Relaxed) {
                    if swapped || env.at("swapped").exists() {
                        exchange();
                        swapped = !swapped;
                    }
                    std::thread::yield_now();
                }
                if swapped {
                    exchange();
                }
            });
            let _stop = Stop(&stop);
            run(&env, "touch @/outside/pwn; cat @/private/key @/empty/key; true")
        });
        assert!(env.at("swapped").exists(), "沒有開始互換");
        std::fs::remove_file(env.at("swapped")).unwrap();
        let (text, _) = run.result(0);
        assert!(!text.contains("LEAKED") && !env.at("outside/pwn").exists(), "第 {i} 次：{text}");
    }
}
