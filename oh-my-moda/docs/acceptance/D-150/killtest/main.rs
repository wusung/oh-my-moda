//! D-150 強殺實測小程式（放在 <專案>/src/main.rs）。尚未編譯過：2027-01-01 被 cargo-gate 擋下。
//! 用法：d150-killtest <wait|normal|panic> <ommd 路徑> <隔離 HOME>
//! `--features control` 改引用 <專案>/control/pty.rs（只拿掉兩處 O_CLOEXEC 的複本，signals.rs 同放）。

#[cfg(not(feature = "control"))]
#[path = "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/it/common/pty.rs"]
mod pty;
#[cfg(feature = "control")]
#[path = "../control/pty.rs"]
mod pty;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::sync::{mpsc, Arc, Barrier};
use std::time::Duration;

/// 本機 stub：一律回 404，不接觸真實服務。
fn stub() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let _ = s.read(&mut [0u8; 8192]);
            let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        }
    });
    port
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, mode, bin, home] = &args[..] else { panic!("usage: <wait|normal|panic> <ommd> <home>") };
    let url = format!("http://127.0.0.1:{}", stub());
    let opened = Arc::new(Barrier::new(2)); // 兩組 PTY 都開好才啟動，讓繼承（若有）必然發生
    let release = Arc::new(Barrier::new(3));
    let (tx, rx) = mpsc::channel();
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let (mode, bin, home, url) = (mode.clone(), bin.clone(), home.clone(), url.clone());
            let (opened, release, tx) = (opened.clone(), release.clone(), tx.clone());
            std::thread::spawn(move || {
                let (master, slave) = pty::open(Some((120, 40)));
                opened.wait();
                let mut cmd = Command::new(&bin);
                cmd.env_clear()
                    .env("PATH", "/usr/bin:/bin")
                    .env("TERM", "xterm-256color")
                    .env("HOME", &home)
                    .env("OMMD_BASE_URL", &url)
                    .env("OMMD_AUTH_TOKEN", "test-fake-token")
                    .env("OMMD_TRUST_WORKSPACE", "1")
                    .current_dir(&home);
                // SAFETY: alarm 為 async-signal-safe；時限跨 exec 保留，不改變行程結構。
                unsafe {
                    cmd.pre_exec(|| {
                        libc::alarm(60);
                        Ok(())
                    });
                }
                let child = pty::spawn(cmd, &slave);
                drop(slave);
                let mut out = master.try_clone().expect("dup master");
                let (ready_tx, ready_rx) = mpsc::channel();
                std::thread::spawn(move || {
                    let (mut seen, mut buf) = (Vec::new(), [0u8; 4096]);
                    while let Ok(n @ 1..) = out.read(&mut buf) {
                        seen.extend_from_slice(&buf[..n]);
                        if String::from_utf8_lossy(&seen).contains('❯') {
                            let _ = ready_tx.send(());
                        }
                    }
                });
                let ready = ready_rx.recv_timeout(Duration::from_secs(20)).is_ok();
                tx.send((child.id(), ready)).expect("send pid");
                release.wait();
                if mode == "panic" {
                    panic!("D-150 刻意 panic");
                }
                drop((child, master));
            })
        })
        .collect();
    for _ in 0..2 {
        let (pid, ready) = rx.recv().expect("pid");
        println!("CHILD {pid} ready={ready}");
    }
    println!("READY {}", std::process::id());
    if mode == "wait" {
        std::thread::sleep(Duration::from_secs(60)); // 等外部 SIGKILL
        std::process::exit(2);
    }
    release.wait();
    for t in threads {
        println!("JOIN ok={}", t.join().is_ok());
    }
}
