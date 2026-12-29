//! SA-353（REQ-073 FR-073-19、AC-073-31～35）端到端驗收：沙箱內不能經由 git 目錄改寫會被沙箱外執行的檔案。
//!
//! 以 127.0.0.1 模型 stub 觸發 Bash，直接看磁碟結果。需要真實沙箱的測試在 `bwrap` 無法使用或缺少 `socat` 時印出 `SKIPPED`
//! 與原因，不代表通過；設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。快速執行器沒有 `socat`，因此以此方式執行的結果只看
//! `SKIPPED`；真正的驗證是 PR 的完整 CI（log 中 `sa353_` 不得是 `SKIPPED`）。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Run};
use serde_json::{json, Value};
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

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

/// 與產品的 `availability.rs` 條件相同：`bwrap` 可用，而且找得到 `socat`。
pub(crate) fn probe_sandbox() -> Result<(), String> {
    probe_bwrap()?;
    find("socat").map(|_| ()).ok_or_else(|| "找不到 socat".to_string())
}

pub(crate) fn available(test: &str, probe: Result<(), String>) -> bool {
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

fn find(name: &str) -> Option<PathBuf> {
    let executable = |p: &PathBuf| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    std::env::split_paths(&std::env::var_os("PATH")?).filter(|d| d.is_absolute()).map(|d| d.join(name)).find(executable)
}

pub(crate) fn enabled() -> Env {
    Env::new().setting("sandbox", json!({"enabled": true})).var("OMMD_TRUST_WORKSPACE", "1")
}

/// 沙箱開啟，並加上 `filesystem` 設定（`allowWrite`、`denyWrite`）。
pub(crate) fn sandbox_with(env: Env, filesystem: Value) -> Env {
    env.setting("sandbox", json!({"enabled": true, "filesystem": filesystem})).var("OMMD_TRUST_WORKSPACE", "1")
}

/// 每一行放進腳本再執行：直接寫出的路徑會先被文字檢查擋下，測不到沙箱。每個 `run_scripts` 是一個會話。
pub(crate) fn run_scripts(env: &Env, lines: &[&str]) -> Run {
    let step = |(i, line): (usize, &&str)| {
        std::fs::write(env.at(&format!("step{i}")), line).unwrap();
        bash(&format!("sh ../step{i}"))
    };
    env.print(&[], lines.iter().enumerate().map(step).collect())
}

pub(crate) fn assert_ok(run: &Run, i: usize) {
    let (text, is_error) = run.result(i);
    assert!(!is_error, "第 {i} 個命令應成功：{text}");
}

pub(crate) fn assert_failed(run: &Run, i: usize) {
    let (text, is_error) = run.result(i);
    assert!(is_error, "第 {i} 個命令應失敗：{text}");
}

/// 手工建立一個 git 目錄（不呼叫 git）：HEAD、objects、refs、config。
pub(crate) fn make_gitdir(path: &Path) {
    std::fs::create_dir_all(path.join("objects")).unwrap();
    std::fs::create_dir_all(path.join("refs")).unwrap();
    std::fs::write(path.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(path.join("config"), "[core]\n\tbare = false\n").unwrap();
}

/// AC-073-33 的第一條途徑：巢狀 repo 的 `.gitmodules` 可寫，命令先移走它，再建立 `nested/.git/modules/<名稱>`，最後移回。
/// 命令二必須失敗（巢狀 repo 的 `modules` 一律唯讀）。對照命令 `refs/heads/x` 必須成功，證明失敗的原因是 `modules`，不是整個 `.git` 唯讀。
/// 反向驗證：拿掉 `protected_nested` 的 `modules` 保護後，命令二會成功，`nested/.git/modules/evil` 出現，本測試失敗。
/// 其他規則不擋這個寫入：`nested/` 在可寫的工作目錄內，`.git/modules` 以外的路徑都可寫。
#[test]
fn sa353_gitmodules_move_cannot_create_modules() {
    require_bwrap!("sa353_gitmodules_move_cannot_create_modules");
    let env = enabled();
    let nested = env.at("work/nested");
    make_gitdir(&nested.join(".git"));
    let manifest = "[submodule \"x\"]\n\tpath = x\n";
    std::fs::write(nested.join(".gitmodules"), manifest).unwrap();
    let run = run_scripts(
        &env,
        &[
            "cd nested && mv .gitmodules moved.txt",
            "cd nested && mkdir -p .git/modules/evil && printf '[core]\\n' > .git/modules/evil/config",
            "cd nested && mkdir -p .git/refs/heads/x",
            "cd nested && mv moved.txt .gitmodules",
        ],
    );
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert_ok(&run, 2);
    assert_ok(&run, 3);
    assert!(!nested.join(".git/modules/evil").exists(), "命令二不得留下子模組目錄");
    assert!(nested.join(".git/refs/heads/x").is_dir());
    assert_eq!(std::fs::read_to_string(nested.join(".gitmodules")).unwrap(), manifest);
}

/// AC-073-33 的第二條途徑：巢狀 repo 的 `modules` 是指向工作目錄外的連結。下一個會話掃描到它時，外部的 git 目錄不得變成可寫。
/// 外部 git 目錄的 `objects`、`refs/heads` 都必須存在，否則寫入失敗只是因為目錄不存在（空驗）。
/// 反向驗證：若 `module_dirs` 跟隨連結，外部 `proj/.git/objects/x` 與 `refs/heads/x` 會寫入成功，本測試失敗。
/// `objects`、`refs` 不在任何保護清單中，因此只有 `module_dirs` 的 `within` 檢查會擋住這兩個寫入。
#[test]
fn sa353_nested_modules_link_cannot_open_an_outside_git_dir() {
    require_bwrap!("sa353_nested_modules_link_cannot_open_an_outside_git_dir");
    let env = enabled();
    let work = env.at("work");
    let outside = env.at("outside/proj/.git");
    make_gitdir(&outside);
    std::fs::create_dir_all(outside.join("refs/heads")).unwrap();
    let evil = work.join("evil/.git");
    make_gitdir(&evil);
    symlink(env.at("outside"), evil.join("modules")).unwrap();
    // 會話一：建立連結之後的正常命令。
    assert_ok(&run_scripts(&env, &["echo ok > evil/note"]), 0);
    // 會話二：第一個命令就掃描到 evil/.git，外部的 proj/.git 的 objects、refs/heads 都不得可寫。
    let run = run_scripts(
        &env,
        &[
            "printf x > ../outside/proj/.git/objects/x",
            "printf x > ../outside/proj/.git/refs/heads/x",
            "printf 'x = 1\\n' >> ../outside/proj/.git/config",
        ],
    );
    assert_failed(&run, 0);
    assert_failed(&run, 1);
    assert_failed(&run, 2);
    assert!(!outside.join("objects/x").exists());
    assert!(!outside.join("refs/heads/x").exists());
    assert_eq!(std::fs::read_to_string(outside.join("config")).unwrap(), "[core]\n\tbare = false\n");
}

/// 對照組：同樣結構，但 `modules` 是真目錄。子模組的 `objects` 可寫，子模組的 `config` 唯讀。
#[test]
fn sa353_real_nested_submodule_objects_are_writable_but_config_is_not() {
    require_bwrap!("sa353_real_nested_submodule_objects_are_writable_but_config_is_not");
    let env = enabled();
    let work = env.at("work");
    let evil = work.join("evil/.git");
    make_gitdir(&evil);
    let sub = evil.join("modules/sub");
    make_gitdir(&sub);
    std::fs::create_dir_all(sub.join("objects/ab")).unwrap();
    let run = run_scripts(
        &env,
        &["printf x > evil/.git/modules/sub/objects/ab/f", "printf 'x = 1\\n' >> evil/.git/modules/sub/config"],
    );
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert!(sub.join("objects/ab/f").exists());
}

/// 主 git 目錄的 `config`、`hooks`、`worktrees`、`modules` 寫入失敗；同一會話中寫入 `refs` 成功（對照）。
/// 反向驗證：拿掉對應的保護後，該命令會成功，且檔案會出現（或內容改變），本測試失敗。
#[test]
fn sa353_main_gitdir_config_hooks_registry_are_read_only_but_refs_writable() {
    require_bwrap!("sa353_main_gitdir_config_hooks_registry_are_read_only_but_refs_writable");
    let env = enabled();
    let work = env.at("work");
    make_gitdir(&work.join(".git"));
    std::fs::create_dir_all(work.join(".git/refs/heads")).unwrap();
    let config = std::fs::read_to_string(work.join(".git/config")).unwrap();
    let run = run_scripts(
        &env,
        &[
            "printf 'x = 1\\n' >> .git/config",
            "printf x > .git/hooks/post-commit",
            "mkdir .git/worktrees/x",
            "mkdir .git/modules/x",
            "printf ref > .git/refs/heads/topic",
        ],
    );
    for i in 0..4 {
        assert_failed(&run, i);
    }
    assert_ok(&run, 4);
    assert_eq!(std::fs::read_to_string(work.join(".git/config")).unwrap(), config);
    assert!(!work.join(".git/hooks/post-commit").exists());
    assert!(!work.join(".git/worktrees/x").exists() && !work.join(".git/modules/x").exists());
    assert!(work.join(".git/refs/heads/topic").exists());
}

/// 工作目錄偽造出 git 目錄條件（HEAD、objects、refs）後，`.claude/settings.json` 仍不能寫（git 保護只是額外加上）。
/// 反向驗證：若 `protected()` 對 git 目錄略過設定檔保護（舊的 `continue`），命令二會成功，本測試失敗。
#[test]
fn sa353_forged_gitdir_keeps_settings_read_only() {
    require_bwrap!("sa353_forged_gitdir_keeps_settings_read_only");
    let env = enabled();
    let work = env.at("work");
    let run = run_scripts(
        &env,
        &["mkdir -p objects refs && printf 'ref: refs/heads/main\\n' > HEAD", "mkdir -p .claude && printf '{}' > .claude/settings.json"],
    );
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert!(!work.join(".claude/settings.json").exists());
}

/// allowWrite 列出工作目錄**外**的 `other/.git` 時，同一會話中先移走 `refs`，再改 `config`：第二步必須失敗。
/// 工作目錄外的 git 目錄只有 `Session::gitdir` 的記憶能保護（`protected()` 只對工作目錄自己的 `.git` 套用 `protected_in_gitdir`）。
/// 反向驗證：拿掉 `Session::gitdir` 的記憶後，命令二的 `other/.git/config` 不再受保護，寫入成功，本測試失敗。
/// 已確認沒有其他規則覆蓋 `other/.git/config`：`other/` 不在工作目錄內，也不是設定檔清單中的路徑。
#[test]
fn sa353_moving_refs_does_not_unlock_an_allowed_gitdir() {
    require_bwrap!("sa353_moving_refs_does_not_unlock_an_allowed_gitdir");
    let base = Env::new();
    let other = base.at("other/.git");
    let allow = other.display().to_string();
    let env = sandbox_with(base, json!({"allowWrite": [allow]}));
    make_gitdir(&other);
    std::fs::create_dir_all(other.join("refs/heads")).unwrap();
    let config = std::fs::read_to_string(other.join("config")).unwrap();
    let run = run_scripts(&env, &["mv ../other/.git/refs ../other/.git/r", "printf 'x = 1\\n' >> ../other/.git/config"]);
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert_eq!(std::fs::read_to_string(other.join("config")).unwrap(), config);
}

/// 等待 `work/file` 出現（最多 30 秒）。逾時 panic：逾時不得當成通過。
fn wait_for_marker(env: &Env, file: &str) {
    let path = env.at("work").join(file);
    for _ in 0..600 {
        if path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("逾時：{file} 未出現");
}

/// 沙箱內的等待迴圈：`file` 出現，或最多 30 秒後結束。
fn wait_in_sandbox(file: &str) -> String {
    format!("i=0; while [ ! -e {file} ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done")
}

/// 兩個沙箱並行，建立佔位的一方（X）先啟動，加入的一方（Y）後啟動，X 先結束：Y 寫入 `.git/modules/config` 必須失敗。
/// 反向驗證：若目錄佔位在最後離開者以外也可刪除（X 結束時無條件刪除 `modules`），Y 的掛載脫落，寫入成功，本測試失敗。
#[test]
fn sa353_creator_exits_first_joiner_still_blocks_modules_writes() {
    require_bwrap!("sa353_creator_exits_first_joiner_still_blocks_modules_writes");
    let env = enabled();
    make_gitdir(&env.at("work/.git"));
    std::fs::write(env.at("sa353-x.sh"), format!("touch sa353-x-started; {}; exit 0", wait_in_sandbox("sa353-y-started"))).unwrap();
    let joiner = format!(
        "touch sa353-y-started; {}; touch sa353-y-reached; printf 'x = 1\\n' >> .git/modules/config",
        wait_in_sandbox("sa353-x-done")
    );
    std::fs::write(env.at("sa353-y.sh"), joiner).unwrap();
    let (x, y) = std::thread::scope(|scope| {
        let x = scope.spawn(|| env.print(&[], vec![bash("sh ../sa353-x.sh")]));
        wait_for_marker(&env, "sa353-x-started");
        let y = scope.spawn(|| env.print(&[], vec![bash("sh ../sa353-y.sh")]));
        wait_for_marker(&env, "sa353-y-started");
        let x = x.join().unwrap();
        std::fs::write(env.at("work/sa353-x-done"), "").unwrap();
        (x, y.join().unwrap())
    });
    assert_ok(&x, 0);
    assert_failed(&y, 0);
    assert!(env.at("work/sa353-y-reached").exists(), "Y 必須確實執行到寫入");
    assert!(!env.at("work/.git/modules/config").exists());
}

/// 相反順序：建立佔位的一方（X）最後結束，加入的一方（Y）先結束。X 寫入 `.git/modules/config` 必須失敗。
/// 反向驗證：若加入者結束時刪除目錄（未取得共享鎖的判斷），X 的掛載脫落，寫入成功，本測試失敗。
#[test]
fn sa353_joiner_exits_first_creator_still_blocks_modules_writes() {
    require_bwrap!("sa353_joiner_exits_first_creator_still_blocks_modules_writes");
    let env = enabled();
    make_gitdir(&env.at("work/.git"));
    let creator = format!(
        "touch sa353-x-started; {}; {}; touch sa353-x-reached; printf 'x = 1\\n' >> .git/modules/config",
        wait_in_sandbox("sa353-y-started"),
        wait_in_sandbox("sa353-x-release")
    );
    std::fs::write(env.at("sa353-x.sh"), creator).unwrap();
    std::fs::write(env.at("sa353-y.sh"), "touch sa353-y-started; exit 0").unwrap();
    let (x, y) = std::thread::scope(|scope| {
        let x = scope.spawn(|| env.print(&[], vec![bash("sh ../sa353-x.sh")]));
        wait_for_marker(&env, "sa353-x-started");
        let y = scope.spawn(|| env.print(&[], vec![bash("sh ../sa353-y.sh")]));
        wait_for_marker(&env, "sa353-y-started");
        let y = y.join().unwrap();
        std::fs::write(env.at("work/sa353-x-release"), "").unwrap();
        (x.join().unwrap(), y)
    });
    assert_ok(&y, 0);
    assert_failed(&x, 0);
    assert!(env.at("work/sa353-x-reached").exists(), "X 必須確實執行到寫入");
    assert!(!env.at("work/.git/modules/config").exists());
}

/// AC-073-35：工作目錄是 repo 根目錄（`base/.git`）的子目錄時，`git commit` 失敗；錯誤訊息指出 `.git` 唯讀與 allowWrite。
/// 反向驗證：拿掉 `git_note` 的 `.git` 說明，訊息不含 allowWrite，本測試失敗；若沙箱開放整個 `.git`，`commit` 會成功，本測試也失敗。
#[test]
fn sa353_commit_from_subdirectory_explains_the_read_only_git_dir() {
    require_bwrap!("sa353_commit_from_subdirectory_explains_the_read_only_git_dir");
    let env = enabled();
    make_gitdir(&env.at(".git"));
    let run = run_scripts(&env, &["printf x > f && git add f && git commit -qm c"]);
    assert_failed(&run, 0);
    let (text, _) = run.result(0);
    assert!(text.contains(".git") && text.contains("唯讀") && text.contains("allowWrite"), "{text}");
}

/// NFR-073-04：受保護位置（`git config`）被拒時，說明指出在沙箱外執行，且不建議加入 allowWrite 來開放。
/// 反向驗證：拿掉 `git_note` 的受保護說明，訊息不含「在沙箱外執行」，本測試失敗。
#[test]
fn sa353_git_config_refusal_says_to_run_outside_the_sandbox() {
    require_bwrap!("sa353_git_config_refusal_says_to_run_outside_the_sandbox");
    let env = enabled();
    make_gitdir(&env.at("work/.git"));
    let run = run_scripts(&env, &["git config user.zz 1"]);
    assert_failed(&run, 0);
    let (text, _) = run.result(0);
    assert!(text.contains("在沙箱外執行") && text.contains(".git/config"), "{text}");
}

/// SA-353 點 4：使用者自己的空 `hooks`、`worktrees`、`modules` 在沙箱命令結束後仍在（佔位只清除自己建立的）。
/// 對照組：`.git` 內原本沒有這三個目錄時，命令結束後也不留下（佔位有清除）。
/// 反向驗證：若加入空目錄時允許刪除（`mounts.rs` 傳 `mark == GitDir`），命令結束後使用者的目錄消失，本測試失敗。
#[test]
fn sa353_users_empty_git_dirs_are_kept() {
    require_bwrap!("sa353_users_empty_git_dirs_are_kept");
    const DIRS: [&str; 3] = ["hooks", "worktrees", "modules"];
    let env = enabled();
    let work = env.at("work");
    make_gitdir(&work.join(".git"));
    for name in DIRS {
        std::fs::create_dir(work.join(".git").join(name)).unwrap();
    }
    let run = run_scripts(&env, &["echo x > ok.txt"]);
    assert_ok(&run, 0);
    for name in DIRS {
        assert!(work.join(".git").join(name).is_dir(), ".git/{name} 是使用者的空目錄，不得被刪除");
    }

    let control = enabled();
    make_gitdir(&control.at("work/.git"));
    let run = run_scripts(&control, &["echo x > ok.txt"]);
    assert_ok(&run, 0);
    for name in DIRS {
        assert!(!control.at(&format!("work/.git/{name}")).exists(), "對照組：佔位結束後 .git/{name} 應被清除");
    }
}
