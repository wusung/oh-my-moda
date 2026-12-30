//! 命令啟動前的準備（SA-336 裁決 1～3）：socketpair、socket 過濾程式、ommd 自身執行檔的 fd，
//! 以及監督執行緒要做的 listener 交接。任何一步失敗都回錯誤，命令不執行。

use std::fs::File;
use std::net::TcpListener;
use std::os::fd::{AsFd, AsRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Once};

use anyhow::Context as _;
use oh_my_moda_config::settings::sandbox::SandboxSettings;
use oh_my_moda_config::settings::PermissionMode;

use super::launcher;
use super::proxy::{self, Proxy};
use super::seccomp;
use crate::tool::sandbox::consent::Consent;
use crate::tool::sandbox::judge::Judge;
use super::Policy;

/// 命令行要用到的 fd（數字），以及要留到命令結束的所有權。
pub struct Prepared {
    /// 子行程端 socketpair（C）。
    pub child: RawFd,
    /// ommd 自己的執行檔（E）。
    pub exe: RawFd,
    /// socket 過濾程式的讀取端，交給 bwrap `--seccomp`；不套用時為 `None`。
    pub seccomp: Option<RawFd>,
    /// 交給監督執行緒的部分。
    pub wait: Wait,
    /// 留到命令結束的 fd。
    pub keep: Vec<OwnedFd>,
}

/// 監督執行緒等待 listener 所需的狀態。
pub struct Wait {
    /// 父行程端 socketpair。
    parent: OwnedFd,
    /// 父行程端持有的子行程端副本；沙箱 1 號行程建立後丟棄，之後 `parent` 才能在啟動程式失敗時感知。
    child: Option<OwnedFd>,
    policy: Arc<Policy>,
}

impl Wait {
    /// 丟棄父行程端持有的子行程端副本。呼叫時沙箱 1 號行程已建立，它已繼承 C。
    pub fn release_child(&mut self) {
        self.child.take();
    }

    /// 等待啟動程式傳回 listener，之後啟動 proxy。`pidfd` 為沙箱 1 號行程。
    pub fn start(self, pidfd: &OwnedFd) -> Result<Proxy, String> {
        let listener = launcher::receive(&self.parent, pidfd.as_fd(), launcher::RECEIVE_TIMEOUT)
            .map_err(|e| format!("沙箱網路啟動失敗：{e}"))?;
        proxy::start(TcpListener::from(listener), self.policy).map_err(|e| format!("無法啟動沙箱的 proxy：{e}"))
    }
}

/// 準備一個命令的網路設定。
pub fn prepare(settings: &SandboxSettings, mode: PermissionMode, judge: Option<Judge>, consent: Consent) -> anyhow::Result<Prepared> {
    let policy = Policy::new(settings, mode, judge, consent).map_err(|e| anyhow::anyhow!("上游 proxy 設定錯誤，命令未執行：{e}"))?;
    let mut keep = Vec::new();
    let seccomp = if settings.network.allow_all_unix_sockets {
        None
    } else {
        match seccomp::host_program() {
            Ok(Some(bytes)) => {
                let fd = seccomp::write_program(&bytes).context("無法寫入 socket 過濾程式，命令未執行")?;
                let raw = fd.as_raw_fd();
                keep.push(fd);
                Some(raw)
            }
            Ok(None) => {
                warn_unfiltered();
                None
            }
            Err(e) => anyhow::bail!("無法產生 socket 過濾程式，命令未執行：{e}"),
        }
    };
    let (parent, child) = UnixStream::pair().context("無法建立沙箱網路的 socketpair，命令未執行")?;
    let (parent, child) = (OwnedFd::from(parent), OwnedFd::from(child));
    let child_raw = child.as_raw_fd();
    let exe = File::open("/proc/self/exe").context("無法開啟 ommd 的執行檔，命令未執行")?;
    let exe = OwnedFd::from(exe);
    let exe_raw = exe.as_raw_fd();
    keep.push(exe);
    Ok(Prepared {
        child: child_raw,
        exe: exe_raw,
        seccomp,
        wait: Wait { parent, child: Some(child), policy },
        keep,
    })
}

/// 不支援的架構只警告一次（FR-073-10）。
fn warn_unfiltered() {
    static WARNED: Once = Once::new();
    WARNED.call_once(|| {
        oh_my_moda_config::terminal_output::print(|| {
            eprintln!("ommd: warning: sandbox：此架構沒有 socket 過濾（只支援 x86_64 與 aarch64），命令仍在獨立的網路命名空間內執行");
        });
    });
}
