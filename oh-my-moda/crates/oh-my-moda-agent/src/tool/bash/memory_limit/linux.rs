//! Linux 的實作：每個會話一個 systemd user slice，上限設在 slice（FR-191-10、NFR-191-05）。
//!
//! 探測只做一次：設定 slice 上限，再以相同參數啟動 `true`；任一步失敗或超過 [`BUDGET`] → 整個會話停用。

use super::parse::{self, Limit};
use oh_my_moda_config::debug;
use oh_my_moda_config::env::lookup_env;
use oh_my_moda_config::env::subprocess::sensitive_command;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, Once, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

/// 探測的總時限（NFR-191-05）。
const BUDGET: Duration = Duration::from_secs(2);
/// 會話結束時停止 slice 的時限；超過就放棄等待，不讓 ommd 離開時卡住。
const STOP_BUDGET: Duration = Duration::from_secs(3);
/// slice 名稱前綴；清理舊 slice 時只看這個前綴。名稱不可含 `-`：systemd 會把 `-` 當成階層，多建上層 slice 且 revert 後仍留著。
const PREFIX: &str = "ommd_tool_";

/// 本會話的 slice 與程式路徑。
pub struct Session {
    pub systemd_run: PathBuf,
    pub systemctl: PathBuf,
    pub slice: String,
}

static SESSION: OnceLock<Option<Session>> = OnceLock::new();
static DISABLED: Mutex<Option<String>> = Mutex::new(None);
static AT_EXIT: Once = Once::new();

/// 第一次呼叫時決定：未設定或關閉時為 `None`，且不呼叫任何外部程式。
pub fn session() -> Option<&'static Session> {
    SESSION.get_or_init(init).as_ref()
}

pub fn disabled_reason() -> Option<String> {
    DISABLED.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// 會話結束時停止本會話的 slice（若已建立）。
pub fn end() {
    if let Some(Some(session)) = SESSION.get() {
        stop_and_revert(&session.systemctl, &session.slice, Instant::now() + STOP_BUDGET);
    }
}

fn init() -> Option<Session> {
    let raw = lookup_env(super::LIMIT_VAR)?;
    let bytes = match parse::limit(&raw) {
        Limit::Off => return None,
        Limit::Invalid => {
            debug::log("memory_limit", format!("{} 無法解析，已忽略：{raw:?}", super::LIMIT_VAR));
            return None;
        }
        Limit::Bytes(bytes) => bytes,
    };
    report_exclude_list();
    match start(bytes) {
        Ok(session) => Some(session),
        Err(reason) => {
            debug::log("memory_limit", format!("記憶體上限停用，命令不限制：{reason}"));
            *DISABLED.lock().unwrap_or_else(|e| e.into_inner()) = Some(reason);
            None
        }
    }
}

/// 排除清單的未知名稱與要求納入但本版未納入的種類，各寫一次 debug log（不靜默）。
fn report_exclude_list() {
    let exclude = parse::exclude(lookup_env(super::EXCLUDE_VAR).as_deref());
    for name in &exclude.unknown {
        debug::log("memory_limit", format!("{} 未知的種類已忽略：{name}", super::EXCLUDE_VAR));
    }
    let unlimited: Vec<&str> = exclude.requested_but_unlimited().into_iter().map(parse::Kind::name).collect();
    if !unlimited.is_empty() {
        debug::log(
            "memory_limit",
            format!("{} 要求納入，但本版尚未納入上限，這些種類不受限：{}", super::EXCLUDE_VAR, unlimited.join(",")),
        );
    }
}

fn start(bytes: u64) -> Result<Session, String> {
    let systemd_run = find_program("systemd-run").ok_or("找不到 systemd-run")?;
    let systemctl = find_program("systemctl").ok_or("找不到 systemctl")?;
    let id = uuid::Uuid::new_v4().simple().to_string();
    let session = Session { systemd_run, systemctl, slice: slice_name(std::process::id(), &id[..8]) };
    if let Err(reason) = probe(&session, bytes) {
        stop_and_revert(&session.systemctl, &session.slice, Instant::now() + STOP_BUDGET);
        return Err(reason);
    }
    // 探測成功後才清理舊 slice；整個清理共用一個期限，不影響第一個命令的時限（NFR-191-05）。
    cleanup_stale(&session.systemctl, Instant::now() + BUDGET);
    // 必須在任何 `register_pgid` 的 atexit 之前登記：atexit 後登記者先執行，所以先停背景命令、再停 slice。
    AT_EXIT.call_once(|| unsafe {
        libc::atexit(end_at_exit);
    });
    Ok(session)
}

extern "C" fn end_at_exit() {
    super::end_session();
}

/// 設定 slice 上限，再以相同參數啟動 `true`。兩步共用 [`BUDGET`]。
fn probe(session: &Session, bytes: u64) -> Result<(), String> {
    let deadline = Instant::now() + BUDGET;
    let mut set = sensitive_command(&session.systemctl);
    set.args(property_args(&session.slice, bytes));
    run_within(set, deadline).map_err(|e| format!("systemctl set-property 失敗：{e}"))?;
    let mut run = sensitive_command(&session.systemd_run);
    run.args(scope_args(&session.slice)).args(["--", "true"]);
    run_within(run, deadline).map_err(|e| format!("systemd-run 探測失敗：{e}"))?;
    Ok(())
}

/// 清理先前 ommd 異常結束留下的 slice：名稱前綴相符、所屬 PID 已不存在、且沒有行程。其他 unit 不碰。
/// `deadline` 是整個清理共用的期限；到期就停止，剩下的留給下次啟用。
fn cleanup_stale(systemctl: &Path, deadline: Instant) {
    let mut list = sensitive_command(systemctl);
    list.args(["--user", "list-units", "--all", "--type=slice", "--plain", "--no-legend", "--no-pager", "ommd_tool_*.slice"]);
    let Ok(text) = run_within(list, deadline) else { return };
    for unit in text.lines().filter_map(|line| line.split_whitespace().next()) {
        if Instant::now() >= deadline {
            return;
        }
        let Some(pid) = slice_pid(unit) else { continue };
        if Path::new(&format!("/proc/{pid}")).exists() || !cgroup_empty(systemctl, unit, deadline) {
            continue;
        }
        stop_and_revert(systemctl, unit, deadline);
    }
}

/// slice 名稱 `ommd_tool_<pid>_<rand>.slice`。
pub(super) fn slice_name(pid: u32, rand: &str) -> String {
    format!("{PREFIX}{pid}_{rand}.slice")
}

/// `ommd_tool_<pid>_<rand>.slice` 的 PID。
pub(super) fn slice_pid(unit: &str) -> Option<u32> {
    unit.strip_prefix(PREFIX)?.strip_suffix(".slice")?.split('_').next()?.parse().ok()
}

/// slice 內沒有行程。行程在 slice 底下的 scope 裡，所以看 `cgroup.events` 的 `populated` 行（slice 本身的 `cgroup.procs` 為空）。
/// 沒有 cgroup 或檔案不存在視為空；其他讀取錯誤視為仍有行程。
fn cgroup_empty(systemctl: &Path, unit: &str, deadline: Instant) -> bool {
    let mut show = sensitive_command(systemctl);
    show.args(["--user", "show", "-p", "ControlGroup", "--value", unit]);
    let Ok(text) = run_within(show, deadline) else { return false };
    let path = text.trim();
    if path.is_empty() {
        return true;
    }
    match std::fs::read_to_string(format!("/sys/fs/cgroup{path}/cgroup.events")) {
        Ok(events) => events_say_empty(&events),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

/// `cgroup.events` 內容是否有 `populated 0` 一行。沒有這一行（含空字串）不算空。
pub(super) fn events_say_empty(events: &str) -> bool {
    events.lines().any(|line| line.trim() == "populated 0")
}

fn stop_and_revert(systemctl: &Path, slice: &str, deadline: Instant) {
    for action in ["stop", "revert"] {
        let mut cmd = sensitive_command(systemctl);
        cmd.args(["--user", action, slice]);
        let _ = run_within(cmd, deadline);
    }
}

/// `systemd-run --user --scope` 的參數（不含程式與 `--`）。`OOMPolicy=continue`：只終止超量的行程，scope 內其他行程（shell、後續命令）照常執行；預設 `stop` 會整個 scope 被停止。
/// `--expand-environment=no`：不展開 `$$`、`${VAR}`；`--description`：不把整條命令寫進 unit 說明（可能含金鑰）。
pub fn scope_args(slice: &str) -> Vec<String> {
    let fixed = ["--user", "--scope", "--quiet", "--collect", "--expand-environment=no", "--description=ommd-tool", "--property=OOMPolicy=continue"];
    fixed.into_iter().map(String::from).chain([format!("--slice={slice}")]).collect()
}

/// `systemctl --user set-property --runtime` 的參數。`MemorySwapMax=0` 必須有，否則超過的部分會換到 swap 而不被終止。
pub fn property_args(slice: &str, bytes: u64) -> Vec<String> {
    let max = format!("MemoryMax={bytes}");
    ["--user", "set-property", "--runtime", slice, max.as_str(), "MemorySwapMax=0"].map(String::from).to_vec()
}

/// 執行到結束或到期（到期則終止），回傳標準輸出。非零結束為錯誤。
fn run_within(mut cmd: Command, deadline: Instant) -> Result<String, String> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut out = String::new();
                if let Some(mut stdout) = child.stdout.take() {
                    use std::io::Read;
                    let _ = stdout.read_to_string(&mut out);
                }
                return if status.success() { Ok(out) } else { Err(format!("結束碼 {status}")) };
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("逾時".to_string());
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// PATH 中的絕對路徑執行檔（與沙箱相同，不採用相對路徑）。
fn find_program(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|candidate| {
            std::fs::metadata(candidate).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
}
