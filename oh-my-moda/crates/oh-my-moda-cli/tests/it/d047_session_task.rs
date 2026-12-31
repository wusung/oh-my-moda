//! D-047：session／task 對應失敗閉鎖的 CLI 行為。
//! 僅加測試，不改實作。
//!
//! 驗收（對應 D-027 黑箱 5b/5c/5d/5e）：
//!   - `--session-id <uuid>` 跨任務復用 → exit 2，fail-closed 錯誤
//!   - `--resume <uuid>` 跨任務復用 → exit 2，fail-closed 錯誤
//!   - `--resume <name>` 跨任務復用 → exit 2（任務不相容的同名 session 被過濾）
//!   - `--continue` 不會載入不同任務目錄下的會話 → rc=1 “no recent session to continue”
//!
//! 自包含：隔離的 HOME、OMMD_SESSIONS_DIR 與 cwd（兩個不同任務目錄
//! SA-204-swe-ommd / SA-205-swe-ommd），流量走本機 echo mock，不碰真端點。

use std::process::{Command, Stdio};
use std::fs;

const SESSION_ID: &str = "123e4567-e89b-12d3-a456-426655440040";
const SESSION_NAME: &str = "d047-cross-task-named";

/// 兩個工作樹目錄，分別推導出不同 task（SA-204-swe-ommd / SA-205-swe-ommd）。
const CWD_A: &str = "SA-204-swe-ommd";
const CWD_B: &str = "SA-205-swe-ommd";

fn ommd(base: &std::path::Path, port: u16, cwd_dir: &str) -> Command {
    let cwd = base.join("cwd").join(cwd_dir);
    fs::create_dir_all(&cwd).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.env("HOME", base.join("home"))
        .env("OMMD_SESSIONS_DIR", base.join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(&cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

/// 建立隔離的 temp dir 與本機 echo mock，回傳 (base_dir, mock_port)。
fn setup() -> (tempfile::TempDir, u16) {
    let base = tempfile::Builder::new()
        .prefix("ommd-d047-")
        .tempdir()
        .expect("create isolated dir");
    for d in ["home", "sessions", "cwd"] {
        fs::create_dir_all(base.path().join(d)).unwrap();
    }
    let port = crate::common::start_echo_mock();
    (base, port)
}

/// 在 cwd_dir 建立（或載入）session 並跑一個 --print 種子訊息，回傳輸出。
fn seed(base: &std::path::Path, port: u16, cwd_dir: &str) -> std::process::Output {
    let out = ommd(base, port, cwd_dir)
        .args(["--session-id", SESSION_ID, "--print", "seed for D-047"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn seed");
    assert!(
        out.status.success(),
        "seed failed in {cwd_dir}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

/// `--session-id <uuid>` 跨任務 → exit 2，fail-closed。
#[test]
fn session_id_cross_task_exits_2() {
    let (base, port) = setup();
    seed(base.path(), port, CWD_B); // task = SA-205-swe-ommd
    // 對照：同樣的 session id 在 CWD_B（本任務）可載入
    let same_out = ommd(base.path(), port, CWD_B)
        .args(["--session-id", SESSION_ID, "--print", "probe"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn session-id same task");
    assert!(
        same_out.status.success(),
        "same-task session-id should succeed: {}",
        String::from_utf8_lossy(&same_out.stderr)
    );
    let out = ommd(base.path(), port, CWD_A)
        .args(["--session-id", SESSION_ID, "--print", "probe"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn session-id");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("does not match"), "stderr: {stderr}");
    assert!(
        stderr.contains("refusing cross-task session reuse"),
        "stderr: {stderr}"
    );
}

/// `--resume <uuid>` 跨任務 → exit 2，fail-closed。
#[test]
fn resume_uuid_cross_task_exits_2() {
    let (base, port) = setup();
    seed(base.path(), port, CWD_B); // task = SA-205-swe-ommd
    // 對照：同樣的 session id 在 CWD_B（本任務）可載入
    let same_out = ommd(base.path(), port, CWD_B)
        .args(["--resume", SESSION_ID, "--print", "probe"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn resume-uuid same task");
    assert!(
        same_out.status.success(),
        "same-task resume should succeed: {}",
        String::from_utf8_lossy(&same_out.stderr)
    );
    let out = ommd(base.path(), port, CWD_A)
        .args(["--resume", SESSION_ID, "--print", "probe"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn resume-uuid");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("does not match"), "stderr: {stderr}");
}

/// `--resume <name>` 跨任務：具名 session 在本任務可續接（對照），跨任務則被
/// `filter_task_compatible_sessions` 過濾後找不到 → exit 2，與 CWD_B 形成對照。
#[test]
fn resume_name_cross_task_exits_2() {
    let (base, port) = setup();
    // 種子：在 CWD_B 建立具名 session（task = SA-205-swe-ommd = CWD_B task）
    let seed_out = ommd(base.path(), port, CWD_B)
        .args(["--name", SESSION_NAME, "--print", "seed for D-047"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn named seed");
    assert!(
        seed_out.status.success(),
        "named seed failed: {}",
        String::from_utf8_lossy(&seed_out.stderr)
    );
    // 對照：同樣的名稱在 CWD_B（本任務）可續接
    let same_out = ommd(base.path(), port, CWD_B)
        .args(["--resume", SESSION_NAME, "--print", "probe"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn resume-name same task");
    assert!(
        same_out.status.success(),
        "same-task resume should succeed: {}",
        String::from_utf8_lossy(&same_out.stderr)
    );
    // 失敗：同樣的名稱在 CWD_A（不同 task）被過濾後找不到 → exit 2
    let out = ommd(base.path(), port, CWD_A)
        .args(["--resume", SESSION_NAME, "--print", "probe"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn resume-name cross task");
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("invalid session id format"),
        "cross-task name resume should report invalid session id format, got: {stderr}"
    );
}

/// `--continue` 不會載入不同任務目錄下的會話：
/// CWD_B（種子所在任務）續接成功；CWD_A（不同任務）找不到 → rc=1。
#[test]
fn continue_filters_mismatched_session() {
    let (base, port) = setup();
    seed(base.path(), port, CWD_B); // 會話記錄 cwd = SA-205-swe-ommd，task = SA-205-swe-ommd
    // 對照：在 CWD_B --continue 可找到本任務會話
    let same_out = ommd(base.path(), port, CWD_B)
        .args(["--continue", "--print", "probe"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn continue same task");
    assert!(
        same_out.status.success(),
        "same-task continue should succeed: {}",
        String::from_utf8_lossy(&same_out.stderr)
    );
    // 失敗：在 CWD_A --continue 找不到不同任務的會話 → exit 1
    let out = ommd(base.path(), port, CWD_A)
        .args(["--continue", "--print", "probe"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn continue cross task");
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("no recent session to continue"),
        "stderr: {stderr}"
    );
}
