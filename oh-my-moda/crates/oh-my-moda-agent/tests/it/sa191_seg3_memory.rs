//! SA-191 第 3 段：Bash 命令的記憶體上限（V1～V3、V6、V7）。V4、V5 是 `tool/bash/memory_limit/parse/tests.rs` 的單元測試。
//!
//! 每個測試第一行 `isolated!()`：上限是只在第一次使用時決定的行程全域狀態，且會改環境變數與 PATH。
//! V1、V2、V6 需要真的 `systemd-run --user`；環境不支援時印出 `SKIPPED（未驗證）` 與原因，不標通過。
//! V3、V7 以 stub 的 `systemd-run`／`systemctl` 執行，不依賴環境。

#![cfg(target_os = "linux")]

use oh_my_moda_agent::tool::bash::memory_limit;
use oh_my_moda_agent::tool::{BashTool, Tool};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

const LIMIT: &str = "CLAUDE_CODE_TOOL_MEMORY_LIMIT";
const EXCLUDE: &str = "CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE";

/// 本機沒有可用的 `systemd-run --user` 時回傳 `true`，並印出 SKIPPED（未驗證）與原因。
fn skip_without_systemd(check: &str) -> bool {
    let out = std::process::Command::new("systemd-run")
        .args(["--user", "--scope", "--quiet", "--collect", "--", "true"])
        .stdin(std::process::Stdio::null())
        .output();
    match out {
        Ok(out) if out.status.success() => false,
        Ok(out) => {
            println!("SKIPPED（未驗證）{check}：systemd-run --user 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim());
            true
        }
        Err(e) => {
            println!("SKIPPED（未驗證）{check}：找不到 systemd-run：{e}");
            true
        }
    }
}

fn set_env(key: &str, value: &str) {
    // SAFETY: 測試以 `isolated!()` 在獨立子行程執行，之後才會啟動任何 Bash 命令。
    unsafe { std::env::set_var(key, value) };
}

fn tool_in(dir: &Path) -> BashTool {
    BashTool::new().with_tasks_dir(dir.to_path_buf())
}

/// 寫入可執行的 stub。
fn write_stub(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// 把 `dir` 放到 PATH 最前面。
fn prepend_path(dir: &Path) {
    let old = std::env::var_os("PATH").unwrap_or_default();
    let new = std::env::join_paths(std::iter::once(dir.to_path_buf()).chain(std::env::split_paths(&old))).unwrap();
    // SAFETY: 同 `set_env`。
    unsafe { std::env::set_var("PATH", new) };
}

/// 配置 128M 後輸出 "alive"。"alive" 不出現在命令文字中，避免誤判。
const ALLOC_128M: &str = r#"perl -e '$x = "a" x (128*1024*1024); print "ali" . "ve\n";'"#;

/// 命令結束碼須為 137（SIGKILL）；`perl` 不存在時是 127，不會通過。
const KILLED: &str = "code=137";

/// V1（AC-191-09）：上限 64M，前景與背景命令各配置約 128M → 被終止；ommd 本身正常。
#[tokio::test]
async fn v1_foreground_and_background_over_limit_are_killed() {
    crate::isolated::isolated!();
    if skip_without_systemd("V1") {
        return;
    }
    set_env(LIMIT, "64M");
    let dir = tempfile::tempdir().unwrap();
    let tool = tool_in(dir.path());

    let fg = tool.invoke(json!({ "command": format!("{ALLOC_128M}; echo \"code=$?\"; echo END") })).await;
    let text = format!("{fg:?}");
    assert!(!text.contains("alive"), "前景命令未被終止：{text}");
    assert!(text.contains(KILLED) && text.contains("END"), "前景命令應以 137 結束：{text}");

    let bg = tool
        .invoke(json!({ "command": format!("{ALLOC_128M}; echo \"code=$?\"; echo END"), "run_in_background": true }))
        .await
        .expect("背景命令應啟動");
    let output = std::path::PathBuf::from(bg["output_file"].as_str().unwrap());
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let text = std::fs::read_to_string(&output).unwrap_or_default();
        if text.contains("END") {
            assert!(!text.contains("alive") && text.contains(KILLED), "背景命令應以 137 結束：{text}");
            break;
        }
        assert!(Instant::now() < deadline, "背景命令逾時未結束：{text}");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    memory_limit::end_session();
}

/// V2：兩個命令同時執行，單獨都低於上限、合計超過 → 至少一個被終止，證明共用上限。
#[tokio::test]
async fn v2_two_commands_share_one_limit() {
    crate::isolated::isolated!();
    if skip_without_systemd("V2") {
        return;
    }
    set_env(LIMIT, "64M");
    // 字串 20M；perl 實際用量約為字串的兩倍（約 40M），單獨執行低於上限 64M，兩個合計超過。
    let hold = r#"perl -e '$x = "a" x (20*1024*1024); sleep 2; print "ali" . "ve\n";'"#;
    let dir = tempfile::tempdir().unwrap();

    // 單獨執行低於上限，必須存活。
    let alone = tool_in(dir.path()).invoke(json!({ "command": hold })).await;
    assert!(format!("{alone:?}").contains("alive"), "單獨執行應存活：{alone:?}");

    let (first, second) = (tool_in(dir.path()), tool_in(dir.path()));
    let (a, b) = tokio::join!(first.invoke(json!({ "command": hold })), second.invoke(json!({ "command": hold })));
    let alive = [a, b].iter().filter(|r| format!("{r:?}").contains("alive")).count();
    assert!(alive < 2, "合計超過上限，至少一個應被終止；兩個都存活");
    memory_limit::end_session();
}

/// 寫入 stub 的 `systemd-run`（記錄呼叫，`exit_code` 決定結束碼）與 `systemctl`（一律成功）。
fn stub_systemd(dir: &Path, exit_code: i32) -> std::path::PathBuf {
    let calls = dir.join("systemd-run.calls");
    write_stub(
        dir,
        "systemd-run",
        &format!("#!/bin/sh\necho called >> '{}'\nexit {exit_code}\n", calls.display()),
    );
    write_stub(dir, "systemctl", "#!/bin/sh\nexit 0\n");
    prepend_path(dir);
    calls
}

/// V3（AC-191-09、NFR-191-05）：`systemd-run` 失敗 → 命令正常完成且只執行一次，停用原因可讀。
#[tokio::test]
async fn v3_failing_systemd_run_runs_command_once_and_reports_reason() {
    crate::isolated::isolated!();
    let stub = tempfile::tempdir().unwrap();
    let calls = stub_systemd(stub.path(), 1);
    set_env(LIMIT, "64M");
    let work = tempfile::tempdir().unwrap();
    let counter = work.path().join("counter.txt");

    let value = tool_in(work.path())
        .invoke(json!({ "command": format!("echo run >> '{}'; echo done", counter.display()) }))
        .await
        .expect("命令應正常完成");
    assert_eq!(value["stdout"].as_str().unwrap().trim(), "done", "{value}");
    assert_eq!(std::fs::read_to_string(&counter).unwrap().lines().count(), 1, "命令只能執行一次");
    assert_eq!(std::fs::read_to_string(&calls).unwrap().lines().count(), 1, "只有探測呼叫 systemd-run");
    let reason = memory_limit::disabled_reason().expect("應記錄停用原因");
    assert!(reason.contains("systemd-run"), "{reason}");
}

/// V7：沒有設定上限變數時，不會呼叫 `systemd-run`，命令照常執行。
#[tokio::test]
async fn v7_without_limit_systemd_run_is_never_called() {
    crate::isolated::isolated!();
    let stub = tempfile::tempdir().unwrap();
    let calls = stub_systemd(stub.path(), 0);
    // SAFETY: 同 `set_env`。
    unsafe {
        std::env::remove_var(LIMIT);
        std::env::remove_var(EXCLUDE);
    }
    let work = tempfile::tempdir().unwrap();

    let value = tool_in(work.path()).invoke(json!({ "command": "echo plain" })).await.expect("命令應成功");
    assert_eq!(value["stdout"].as_str().unwrap().trim(), "plain", "{value}");
    assert!(!calls.exists(), "未設定上限時不可呼叫 systemd-run");
    assert!(memory_limit::disabled_reason().is_none());
}

/// V6：限制啟用時，輸出、結束碼、工作目錄與 `OMMD_SESSION_ID` 和不限制時相同；離開後沒有殘留行程與 slice。
#[tokio::test]
async fn v6_output_matches_unlimited_and_nothing_survives_exit() {
    crate::isolated::isolated!();
    if skip_without_systemd("V6") {
        return;
    }
    set_env(LIMIT, "64M");
    let work = tempfile::tempdir().unwrap();
    let pid_file = work.path().join("sleep.pid");
    let command = format!(
        "echo $$ '${{HOME}}'; pwd; echo \"sid=$OMMD_SESSION_ID\"; sleep 300 >/dev/null 2>&1 & echo $! > '{}'; exit 3",
        pid_file.display()
    );
    let tool = BashTool::with_session_id("sa191-seg3").with_tasks_dir(work.path().to_path_buf());
    let value: Value = tool.invoke(json!({ "command": command })).await.expect("命令應回傳");

    let stdout = value["stdout"].as_str().unwrap();
    let mut lines = stdout.lines();
    let first = lines.next().unwrap();
    let (shell_pid, literal) = first.split_once(' ').expect("echo $$ 與 '${HOME}'");
    assert!(shell_pid.parse::<u32>().is_ok(), "$$ 應為數字：{first}");
    assert_eq!(literal, "${HOME}", "單引號內的 ${{HOME}} 不可被展開");
    let cwd = std::env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(std::path::PathBuf::from(lines.next().unwrap()).canonicalize().unwrap(), cwd);
    assert_eq!(lines.next().unwrap(), "sid=sa191-seg3");
    assert_eq!(value["status"], json!(3), "結束碼須與不限制時相同");

    let slice = memory_limit::current_slice().expect("限制應已啟用");
    let sleep_pid: u32 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    memory_limit::end_session();

    let deadline = Instant::now() + Duration::from_secs(10);
    while Path::new(&format!("/proc/{sleep_pid}")).exists() {
        assert!(Instant::now() < deadline, "離開後仍有殘留行程 {sleep_pid}");
        std::thread::sleep(Duration::from_millis(100));
    }
    let active = std::process::Command::new("systemctl")
        .args(["--user", "is-active", &slice])
        .output()
        .unwrap();
    assert_ne!(String::from_utf8_lossy(&active.stdout).trim(), "active", "slice {slice} 仍在執行");
}
