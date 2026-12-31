//! 在 bubblewrap 內執行一個命令。

use super::availability::{Availability, DISABLE_USERNS, NAMESPACES};
use super::mount_check::{self, Expected as ExpectedMount};
use super::mounts::Mounts;
use super::owner;
use super::policy::{close, Context, Policy};
use super::registry::{self, Registry};
use super::restore::Restored;
use super::session::Session;
use crate::tool::bash::Finished;
use anyhow::Context as _;
use oh_my_moda_config::link_registry::{self, Expected};
use oh_my_moda_config::permission::normalize_path;
use oh_my_moda_config::permission::resolve::walk;
use oh_my_moda_config::rm_guard;
use super::credentials::{failure_note, Credentials};
use super::net::launcher::MARKER;
use super::net::proxy::{Blocked, Proxy};
use super::net::report;
use super::net::setup::{self, Wait};
use oh_my_moda_config::settings::sandbox::{CredentialsPreset, SandboxFilesystem, SandboxSettings};
use oh_my_moda_config::settings::PermissionMode;
use oh_my_moda_config::shell;
use std::io::{ErrorKind, PipeReader, PipeWriter, Read, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd, RawFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::JoinHandle;
use std::time::Duration;

/// 佔位檔被其他沙箱同時建立或刪除時，重新判斷的次數。
const ATTEMPTS: usize = 50;
/// 等沙箱內所有行程結束的上限（毫秒）；行程已收到 SIGKILL。
const EXIT_WAIT_MS: libc::c_int = 5_000;

/// 整個行程共用一份：主會話與子代理都在同一個行程內。
static SESSION: Session = Session::new();

/// 執行中的沙箱；結束或取消時收尾，佔位檔隨 `mounts` 刪除。
pub struct SandboxRun {
    /// 核對掛載並放行命令的執行緒，與 `bwrap` 繼承的兩個 fd（`--info-fd`、`--block-fd`）。
    supervisor: Option<(JoinHandle<Started>, PipeWriter, PipeReader)>,
    /// 命令沒有執行的原因。
    refused: Option<String>,
    mounts: Mounts,
    /// 有登記連結時的命令 id。
    registered: Option<String>,
    /// 本命令隱藏的憑證位置（寫入附註判斷用，FR-073-18）。
    hidden: Vec<PathBuf>,
    /// 命令結束時被網路規則擋下的連線（SA-336；收尾時由 proxy 取出）。
    blocked: Vec<Blocked>,
    /// 留到命令結束的 fd：ommd 的執行檔與 socket 過濾程式。
    _fds: Vec<OwnedFd>,
}

/// 啟動提示只印一次（程序內；子代理與後續命令不重複）。
static ANNOUNCED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `credentials.preset` 無效的警告只印一次（不回顯原值，裁決 4）。
static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 沙箱啟用且命令進入沙箱時，在 stderr 印一次啟動提示（FR-073-18，裁決 11）與 preset 無效警告。stdout 不變。
fn announce(settings: &SandboxSettings, cred: &Credentials) {
    use std::sync::atomic::Ordering;
    if settings.credentials.preset == Some(CredentialsPreset::Invalid) && !WARNED.swap(true, Ordering::Relaxed) {
        oh_my_moda_config::terminal_output::print(|| {
            let _ = writeln!(std::io::stderr(), "sandbox.credentials.preset 的值無效，已視為 \"standard\"；有效值為 \"standard\" 與 \"none\"。");
        });
    }
    if ANNOUNCED.load(Ordering::Relaxed) {
        return;
    }
    // 只決定要不要顯示提示，不是安全判斷：連結指向的位置存在也算存在。
    let exists = |p: &Path| p.exists();
    let Some(text) = cred.startup_hint(&exists) else { return };
    if !ANNOUNCED.swap(true, Ordering::Relaxed) {
        oh_my_moda_config::terminal_output::print(|| {
            let _ = writeln!(std::io::stderr(), "{text}");
        });
    }
}

/// 載入設定時解析並固定各路徑。無法解析的路徑在執行命令時才回報。
pub(super) fn fix_paths(settings: &SandboxSettings) {
    let Ok(cwd) = std::env::current_dir() else { return };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    // 讀不到登記時只判定哪些路徑不開放；沙箱命令會拒絕執行並說明原因。
    let links = Links::open();
    let none = Expected::default();
    let context = Context {
        cwd: &cwd,
        home: home.as_deref(),
        tmp: None,
        additional: &oh_my_moda_config::block::additional_directories(&cwd),
        other_settings: &[],
        shell: None, // 還不需要選用 shell
        session: &SESSION,
        links: links.as_ref().map_or(&none, |links| &links.expected),
        registry: None,
        loading: true,
    };
    if links.is_ok() {
        let cred = Credentials::for_command(settings, &cwd, home.as_deref());
        let _ = Policy::new(&settings.filesystem, &context, &cred);
    } else {
        let allowed = settings.filesystem.allow_write.iter().map(|text| text.trim()).filter(|text| !text.is_empty());
        close(&allowed.map(|text| (text.to_string(), normalize_path(text, &cwd, home.as_deref()))).collect::<Vec<_>>(), &context);
    }
    oh_my_moda_config::block::close_directories(SESSION.closed_paths());
}

/// 印出不開放的可寫路徑，並讓 Write、Edit 採用同一個結果（D-237）。
fn announce_closed() {
    oh_my_moda_config::block::close_directories(SESSION.closed_paths());
    for text in SESSION.take_warnings() {
        oh_my_moda_config::terminal_output::print(|| {
            let _ = writeln!(std::io::stderr(), "ommd: warning: {text}");
        });
    }
}

pub(super) fn prepare(availability: &Availability, command: &str, settings: &SandboxSettings, mode: PermissionMode, judge: Option<super::judge::Judge>, consent: super::consent::Consent) -> anyhow::Result<(Command, SandboxRun)> {
    let (program, nested) = match availability {
        Availability::Full(path) => (path, false),
        Availability::NestedUserns(path) => (path, true),
        Availability::Unavailable(reason) => anyhow::bail!("{reason}"),
    };
    // D-284：bwrap 內的 --chdir 與可寫範圍跟呼叫者執行單元的目錄。
    let cwd = crate::exec_cwd::current()?;
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let tmp = crate::scratchpad::user_tmp();
    let other_settings: Vec<PathBuf> = oh_my_moda_config::env::lookup_env("OMMD_SETTINGS_FILE")
        .map(PathBuf::from)
        .into_iter()
        .chain(oh_my_moda_config::managed_path::managed_settings_path())
        .map(|p| cwd.join(p))
        .collect();
    // 沙箱內以實際的檔案執行：途中的符號連結可能在隱藏的目錄內
    let shell = shell::current();
    let bash = Some(shell.path()).filter(|p| p.is_absolute()); // `sh` 依 PATH 尋找，不能解析成工作目錄內的檔案
    let program_inside = bash.and_then(|p| p.canonicalize().ok()).unwrap_or_else(|| shell.path().to_path_buf());
    let mut links = Links::open()?;
    let context = Context {
        cwd: &cwd,
        home: home.as_deref(),
        shell: bash,
        tmp: tmp.as_ref().map(|(tree, _)| tree.as_path()),
        additional: &oh_my_moda_config::block::additional_directories(&cwd),
        other_settings: &other_settings,
        session: &SESSION,
        links: &links.expected,
        registry: links.dir.as_deref(),
        loading: false,
    };
    let cred = Credentials::for_command(settings, &cwd, home.as_deref());
    announce(settings, &cred);
    let mounts = build_mounts(&settings.filesystem, &context, &cred);
    announce_closed();
    let mut mounts = mounts?;
    let (info, info_writer) = std::io::pipe()?;
    let (gate_reader, gate) = std::io::pipe()?;
    let (info_fd, gate_fd) = (info_writer.as_raw_fd(), gate_reader.as_raw_fd());
    let checks = std::mem::take(&mut mounts.checks);
    // SA-336：網路設定在登記連結之前準備，失敗時不留下登記。
    let net = setup::prepare(settings, mode, judge, consent)?;
    let (net_wait, net_keep): (Wait, Vec<OwnedFd>) = (net.wait, net.keep);
    let registered = links.register(&mounts)?;

    // SA-191 第 3 段：systemd-run 在外、bwrap 在內。唯一插入點是建立命令時，不可事後包一層（會遺失 pre_exec 的 fd）。
    let mut cmd = crate::tool::bash::memory_limit::launcher(program);
    cmd.args(&mounts.args).args(NAMESPACES);
    if !nested {
        cmd.arg(DISABLE_USERNS);
    }
    // SA-336：獨立的網路命名空間；socket 過濾由 --seccomp 套用（不套用時為 allowAllUnixSockets）。
    cmd.arg("--unshare-net");
    if let Some(fd) = net.seccomp {
        cmd.arg("--seccomp").arg(fd.to_string());
    }
    if let Some(id) = &registered {
        cmd.args(owner::mark_args(id));
    }
    cmd.arg("--block-fd").arg(gate_fd.to_string()).arg("--info-fd").arg(info_fd.to_string()).arg("--chdir").arg(&cwd);
    cmd.arg("--");
    // 沙箱內先執行 ommd 的啟動程式（參數：標記、C、E、--），它傳回 listener、設定 proxy 環境變數後 exec 命令。
    cmd.arg(format!("/proc/self/fd/{}", net.exe)).arg(MARKER).arg(net.child.to_string()).arg(net.exe.to_string()).arg("--");
    shell.append_to(&mut cmd, &program_inside, command);
    match &tmp {
        Some((_, dir)) => cmd.env("TMPDIR", dir),
        None => cmd.env_remove("TMPDIR"),
    };
    // SA-336：子行程端 C、ommd 執行檔 E、過濾程式都要由 bwrap 繼承（啟動程式與 --seccomp 需要）。
    let mut inherit: Vec<RawFd> = vec![info_fd, gate_fd, net.child, net.exe];
    inherit.extend(net.seccomp);
    // SAFETY: fork 之後只呼叫 async-signal-safe 的 fcntl，且不配置記憶體；fd 由 SandboxRun 或監督執行緒持有。
    unsafe {
        cmd.pre_exec(move || {
            for fd in &inherit {
                if libc::fcntl(*fd, libc::F_SETFD, 0) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }
    let supervisor = std::thread::Builder::new().name("sandbox".to_string()).spawn(move || supervise(info, gate, &checks, Some(net_wait)));
    // 執行緒建立失敗時命令沒有執行，但已登記：由 `SandboxRun` 收尾。
    let (supervisor, failed) = match supervisor {
        Ok(thread) => (Some((thread, info_writer, gate_reader)), None),
        Err(e) => (None, Some(e)),
    };
    let run = SandboxRun { supervisor, refused: None, mounts, registered, hidden: cred.hidden_locations(), blocked: Vec::new(), _fds: net_keep };
    match failed {
        Some(e) => Err(anyhow::Error::new(e).context("無法建立沙箱，命令未執行")),
        None => Ok((cmd, run)),
    }
}

/// 登記檔與其中的連結。
struct Links {
    /// 登記目錄的實際位置。
    dir: Option<PathBuf>,
    /// 通往登記目錄途中的連結。
    dir_links: Vec<(PathBuf, PathBuf)>,
    expected: Expected,
    /// 持有鎖，從解析路徑到寫入登記都不能有別的會話插入。無法寫入時為原因：
    /// 沒有連結要登記的命令仍可執行。
    registry: std::io::Result<Registry>,
}

impl Links {
    /// 先還原異常結束的 ommd 留下的連結。登記檔損毀時回錯誤。
    fn open() -> anyhow::Result<Self> {
        let Ok(dir) = registry::dir() else {
            let missing = std::io::Error::other("找不到家目錄");
            return Ok(Self { dir: None, dir_links: Vec::new(), expected: Expected::default(), registry: Err(missing) });
        };
        let opened = Registry::open(&dir).and_then(|mut registry| {
            registry::report(&registry.recover(Duration::ZERO)?);
            Ok(registry)
        });
        let unwritable = |e: &std::io::Error| matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem);
        let expected = match &opened {
            Ok(registry) => registry.expected(),
            Err(e) if unwritable(e) => Expected::new(&link_registry::load(&dir)?),
            Err(e) => anyhow::bail!("無法登記符號連結，命令未執行：{e}"),
        };
        let real = walk(&dir, Path::new("/"), &Default::default());
        let real = real.map_err(|e| anyhow::anyhow!("無法保護符號連結的登記，命令未執行：{e}"))?;
        Ok(Self { dir: Some(real.path), dir_links: real.links, expected, registry: opened })
    }

    /// 登記命令能改寫的連結，回傳命令 id；沒有這種連結時不寫入。
    fn register(&mut self, mounts: &Mounts) -> anyhow::Result<Option<String>> {
        // 命令若能改寫通往登記目錄的連結，其他會話就讀不到登記。
        if let Some((link, _)) = self.dir_links.iter().find(|(link, _)| mounts.is_writable(link)) {
            anyhow::bail!("無法保護符號連結的登記，命令未執行：沙箱內可以改寫 {}", link.display());
        }
        if mounts.links.is_empty() {
            return Ok(None);
        }
        let id = uuid::Uuid::new_v4().to_string();
        let registry = self.registry.as_mut().map_err(|e| anyhow::anyhow!("無法登記符號連結，命令未執行：{e}"))?;
        registry.register(&id, &mounts.links).context("無法登記符號連結，命令未執行")?;
        Ok(Some(id))
    }
}

fn build_mounts(fs: &SandboxFilesystem, context: &Context, cred: &Credentials) -> anyhow::Result<Mounts> {
    // 先建立攔截程式，才能掛載它的目錄；無法使用時由建立命令的函式警告
    let rm_guard = rm_guard::root().filter(|_| matches!(rm_guard::status(), Some(Ok(_))));
    for _ in 0..ATTEMPTS {
        match Mounts::build(&Policy::new(fs, context, cred)?.with_rm_guard(rm_guard)) {
            Ok(mounts) => return Ok(mounts),
            Err(e) if e.kind() == ErrorKind::Interrupted => std::thread::yield_now(),
            Err(e) => return Err(anyhow::Error::new(e).context("無法建立沙箱，命令未執行")),
        }
    }
    anyhow::bail!("無法建立沙箱，命令未執行：可寫範圍或受限的路徑持續變動")
}

impl SandboxRun {
    /// 收尾，並回傳要附在結果的說明（一行）。
    pub(crate) fn finish(mut self, output: &Finished) -> Option<String> {
        let restored = self.close();
        let stderr = output.stderr_text();
        let failed = output.status != Some(0);
        let mut notes = Vec::new();
        if let Some(reason) = &self.refused {
            notes.push(format!("{reason}，命令未執行。"));
        } else if failed && stderr.starts_with("bwrap: ") {
            notes.push("沙箱啟動失敗，命令未執行，也沒有改以無沙箱重跑。".to_string());
        } else if is_write_denied(&stderr) || (failed && is_write_denied(&output.stdout_text())) {
            notes.push(
                "沙箱擋下了寫入：只能寫入工作目錄、附加目錄與 $TMPDIR。要開放其他路徑，請使用者在設定的 \
                 sandbox.filesystem.allowWrite 加入該路徑；sandbox.filesystem.denyWrite 所列路徑與設定檔不會因此開放。"
                    .to_string(),
            );
        }
        // SA-336 裁決 9：被網路規則擋下的連線，成功或失敗的命令都列出。
        notes.extend(report::note(&self.blocked));
        // FR-073-18 寫入附註：沙箱內命令失敗，且輸出提到某個被隱藏的憑證位置。
        if failed && self.refused.is_none() {
            let text = format!("{}\n{}", output.stdout_text(), stderr);
            notes.extend(failure_note(&text, &self.hidden));
            notes.extend(super::git_note::note(&text));
        }
        if !restored.is_empty() {
            let list = |paths: Vec<&PathBuf>| paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("、");
            notes.push(format!("沙箱不允許命令改變這些位置的符號連結，已還原：{}。", list(restored.iter().map(|r| &r.link).collect())));
            let moved: Vec<&PathBuf> = restored.iter().filter_map(|r| r.moved.as_ref()).collect();
            if !moved.is_empty() {
                notes.push(format!("命令換上的內容移到：{}。", list(moved)));
            }
        }
        (!notes.is_empty()).then(|| notes.join(" "))
    }

    /// 先等沙箱內的行程全部結束，否則留在背景的命令可以趁佔位檔刪除時寫入。
    fn close(&mut self) -> Vec<Restored> {
        let exited = match self.supervisor.take() {
            None => true, // 沒有啟動 `bwrap`，或已收尾
            Some((thread, info_writer, _gate_reader)) => {
                drop(info_writer);
                thread.join().is_ok_and(|started| {
                    self.refused = started.refused;
                    // 被擋的連線在 proxy 丟棄前取出；proxy 隨這個 closure 結束而停止（SA-336）。
                    self.blocked = started.proxy.as_ref().map(Proxy::blocked).unwrap_or_default();
                    // 沙箱的 1 號行程結束時，核心已終止並回收其中所有行程。
                    match started.process {
                        Process::Gone => true,
                        Process::Unknown => false,
                        Process::Running(pidfd) => mount_check::has_exited(pidfd.as_raw_fd(), EXIT_WAIT_MS),
                    }
                })
            }
        };
        if !exited {
            self.mounts.placeholders.clear(); // 留在原處，由下一個沙箱命令清除
        }
        let Some(id) = self.registered.take() else { return Vec::new() };
        let released = registry::dir().and_then(|dir| Registry::open(&dir)).and_then(|mut registry| {
            // 行程還沒結束就還原，會再被換掉；登記留給之後的命令或 ommd 處理。
            if exited { registry.release(&id) } else { registry.abandon(&id).map(|()| Vec::new()) }
        });
        match released {
            Ok(restored) => {
                registry::report(&restored);
                restored
            }
            // 登記仍在：本行程結束後由下一個 ommd 還原。
            Err(e) => {
                registry::warn(&format!("sandbox：無法還原符號連結：{e}"));
                Vec::new()
            }
        }
    }
}

impl Drop for SandboxRun {
    fn drop(&mut self) {
        self.close();
    }
}

/// 訊息依 `LC_MESSAGES` 翻譯，所以也認中文。
fn is_write_denied(text: &str) -> bool {
    ["Read-only file system", "唯讀檔案系統", "Device or resource busy"].iter().any(|m| text.contains(m))
}

/// 沙箱的 1 號行程。
enum Process {
    /// `bwrap` 在建立沙箱前就失敗，或已結束。
    Gone,
    /// 無從得知是否結束。
    Unknown,
    Running(OwnedFd),
}

/// [`supervise`] 的結果。
struct Started {
    process: Process,
    /// 沒有放行命令的原因。
    refused: Option<String>,
    /// 本命令的網路 proxy（SA-336）；命令結束時由 [`SandboxRun::close`] 取出被擋紀錄後丟棄。
    proxy: Option<Proxy>,
    /// 留到行程結束才關閉：`bwrap` 還在寫入 `--info-fd` 時關閉讀取端會使它終止；
    /// 沒有放行就關閉 `--block-fd` 的寫入端，它會直接執行命令。
    _pipes: (PipeReader, PipeWriter),
}

/// 取得沙箱的 1 號行程，核對掛載後放行命令；不符就終止它。
fn supervise(mut info: PipeReader, mut gate: PipeWriter, checks: &[ExpectedMount], mut net: Option<Wait>) -> Started {
    let process = match read_pid(&mut info) {
        Ok(Some(pid)) => mount_check::open_pidfd(pid).map(|pidfd| pidfd.map(|pidfd| (pid, pidfd))),
        Ok(None) => Ok(None),
        Err(e) => Err(e),
    };
    let mut refused = None;
    let mut proxy = None;
    let process = match process {
        Ok(Some((pid, pidfd))) => {
            // 沙箱 1 號行程已繼承子行程端；丟棄 ommd 的副本，啟動程式失敗時父行程端才會感知。
            if let Some(wait) = net.as_mut() {
                wait.release_child();
            }
            if let Err(reason) = mount_check::verify(pid, &pidfd, checks) {
                mount_check::kill(pidfd.as_fd());
                refused = Some(reason);
            } else {
                let _ = gate.write_all(b"1"); // 失敗代表 `bwrap` 已結束
                // 放行後啟動程式會傳回 listener；交接失敗時沙箱內的命令不會執行（啟動程式不會 exec）。
                if let Some(wait) = net.take() {
                    match wait.start(&pidfd) {
                        Ok(started) => proxy = Some(started),
                        Err(reason) => {
                            mount_check::kill(pidfd.as_fd());
                            refused = Some(reason);
                        }
                    }
                }
            }
            Process::Running(pidfd)
        }
        Ok(None) => Process::Gone,
        Err(e) => {
            // `pidfd_open` 或讀取 `--info-fd` 失敗：命令沒有執行，立即回報原因，
            // 不得以關閉 `--block-fd` 的方式放行命令。
            refused = Some(format!("無法取得沙箱行程：{e}，命令未執行"));
            Process::Gone
        }
    };
    Started { process, refused, proxy, _pipes: (info, gate) }
}

/// 沙箱 1 號行程的 pid；`bwrap` 在建立沙箱前就失敗時回 `None`。它分次寫入，要讀到完整的 JSON。
fn read_pid(info: &mut PipeReader) -> std::io::Result<Option<i64>> {
    let mut text = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        match info.read(&mut buf) {
            Ok(0) if text.is_empty() => return Ok(None),
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(len) => text.extend_from_slice(&buf[..len]),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
        if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&text) {
            return value["child-pid"].as_i64().map(Some).ok_or_else(|| ErrorKind::InvalidData.into());
        }
    }
}

#[cfg(test)]
mod tests;
