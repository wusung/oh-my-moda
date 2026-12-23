//! 在 bubblewrap 內執行一個命令。

use super::availability::{Availability, DISABLE_USERNS, NAMESPACES};
use super::mounts::Mounts;
use super::owner;
use super::policy::{Context, Policy};
use super::registry::{self, Registry};
use super::restore::Restored;
use super::session::Session;
use crate::tool::bash::Finished;
use anyhow::Context as _;
use oh_my_moda_config::link_registry::{self, Expected};
use oh_my_moda_config::permission::resolve::walk;
use oh_my_moda_config::settings::sandbox::SandboxFilesystem;
use std::io::{ErrorKind, PipeReader, PipeWriter, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// 佔位檔被其他沙箱同時建立或刪除時，重新判斷的次數。
const ATTEMPTS: usize = 50;
/// 等沙箱內所有行程結束的上限（毫秒）；行程已收到 SIGKILL。
const EXIT_WAIT_MS: libc::c_int = 5_000;

/// 整個行程共用一份：主會話與子代理都在同一個行程內。
static SESSION: Session = Session::new();

/// 執行中的沙箱；結束或取消時收尾，佔位檔隨 `mounts` 刪除。
pub struct SandboxRun {
    /// `bwrap --info-fd` 的兩端；讀取端可得知沙箱 1 號行程的 pid。
    info: Option<(PipeReader, PipeWriter)>,
    mounts: Mounts,
    /// 有登記連結時的命令 id。
    registered: Option<String>,
}

/// 載入設定時解析並固定各路徑。無法解析的路徑在執行命令時才回報。
pub(super) fn fix_paths(fs: &SandboxFilesystem) {
    let Ok(cwd) = std::env::current_dir() else { return };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let Ok(links) = Links::open() else { return };
    let context = Context {
        cwd: &cwd,
        home: home.as_deref(),
        tmp: None,
        additional: &oh_my_moda_config::block::additional_directories(&cwd),
        other_settings: &[],
        session: &SESSION,
        links: &links.expected,
        registry: None,
        loading: true,
    };
    let _ = Policy::new(fs, &context);
}

pub(super) fn prepare(availability: &Availability, command: &str, fs: &SandboxFilesystem) -> anyhow::Result<(Command, SandboxRun)> {
    let (program, nested) = match availability {
        Availability::Full(path) => (path, false),
        Availability::NestedUserns(path) => (path, true),
        Availability::Unavailable(reason) => anyhow::bail!("{reason}"),
    };
    let cwd = std::env::current_dir()?;
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let tmp = crate::scratchpad::user_tmp();
    let other_settings: Vec<PathBuf> = oh_my_moda_config::env::lookup_env("OMMD_SETTINGS_FILE")
        .map(PathBuf::from)
        .into_iter()
        .chain(oh_my_moda_config::managed_path::managed_settings_path())
        .map(|p| cwd.join(p))
        .collect();
    let mut links = Links::open()?;
    let context = Context {
        cwd: &cwd,
        home: home.as_deref(),
        tmp: tmp.as_ref().map(|(tree, _)| tree.as_path()),
        additional: &oh_my_moda_config::block::additional_directories(&cwd),
        other_settings: &other_settings,
        session: &SESSION,
        links: &links.expected,
        registry: links.dir.as_deref(),
        loading: false,
    };
    let mounts = build_mounts(fs, &context)?;
    let (reader, writer) = std::io::pipe()?;
    let info_fd = writer.as_raw_fd();
    let registered = links.register(&mounts)?;

    let mut cmd = Command::new(program);
    cmd.args(&mounts.args).args(NAMESPACES);
    if !nested {
        cmd.arg(DISABLE_USERNS);
    }
    if let Some(id) = &registered {
        cmd.args(owner::mark_args(id));
    }
    cmd.arg("--info-fd").arg(info_fd.to_string()).arg("--chdir").arg(&cwd);
    cmd.args(["--", "sh", "-c", command]);
    match &tmp {
        Some((_, dir)) => cmd.env("TMPDIR", dir),
        None => cmd.env_remove("TMPDIR"),
    };
    // SAFETY: fork 之後只呼叫 async-signal-safe 的 fcntl；fd 由 SandboxRun 持有到命令結束。
    unsafe {
        cmd.pre_exec(move || match libc::fcntl(info_fd, libc::F_SETFD, 0) {
            -1 => Err(std::io::Error::last_os_error()),
            _ => Ok(()),
        });
    }
    Ok((cmd, SandboxRun { info: Some((reader, writer)), mounts, registered }))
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

fn build_mounts(fs: &SandboxFilesystem, context: &Context) -> anyhow::Result<Mounts> {
    for _ in 0..ATTEMPTS {
        match Mounts::build(&Policy::new(fs, context)?) {
            Ok(mounts) => return Ok(mounts),
            Err(e) if e.kind() == ErrorKind::Interrupted => std::thread::yield_now(),
            Err(e) => return Err(anyhow::Error::new(e).context("無法建立沙箱，命令未執行")),
        }
    }
    anyhow::bail!("無法建立沙箱，命令未執行：受保護的設定檔持續變動")
}

impl SandboxRun {
    /// 收尾，並回傳要附在結果的說明（一行）。
    pub(crate) fn finish(mut self, output: &Finished) -> Option<String> {
        let restored = self.close();
        let stderr = output.stderr_text();
        let failed = output.status != Some(0);
        let mut notes = Vec::new();
        if failed && stderr.starts_with("bwrap: ") {
            notes.push("沙箱啟動失敗，命令未執行，也沒有改以無沙箱重跑。".to_string());
        } else if is_write_denied(&stderr) || (failed && is_write_denied(&output.stdout_text())) {
            notes.push(
                "沙箱擋下了寫入：只能寫入工作目錄、附加目錄與 $TMPDIR。要開放其他路徑，請使用者在設定的 \
                 sandbox.filesystem.allowWrite 加入該路徑；sandbox.filesystem.denyWrite 所列路徑與設定檔不會因此開放。"
                    .to_string(),
            );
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
        let Some((reader, writer)) = self.info.take() else { return Vec::new() };
        drop(writer);
        let exited = wait_for_exit(reader);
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

/// 沙箱的 1 號行程結束時，核心已終止並回收其中所有行程。逾時回 `false`。
fn wait_for_exit(mut info: PipeReader) -> bool {
    let mut buf = [0u8; 1024];
    let len = loop {
        match info.read(&mut buf) {
            Ok(0) => return true, // bwrap 在建立沙箱前就失敗
            Ok(len) => break len,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    };
    let pid = serde_json::from_slice::<serde_json::Value>(&buf[..len]).ok().and_then(|v| v["child-pid"].as_i64());
    let Some(pid) = pid else { return false };
    // SAFETY: pidfd_open 只讀取 pid；成功時回傳新的 fd，由 OwnedFd 接手。
    let pidfd = unsafe {
        match libc::syscall(libc::SYS_pidfd_open, pid, 0) {
            -1 => return std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH),
            fd => OwnedFd::from_raw_fd(fd as i32),
        }
    };
    let mut poll = libc::pollfd { fd: pidfd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: 只傳入一個有效的 pollfd。
    unsafe { libc::poll(&mut poll, 1, EXIT_WAIT_MS) == 1 }
}

#[cfg(test)]
mod tests;
