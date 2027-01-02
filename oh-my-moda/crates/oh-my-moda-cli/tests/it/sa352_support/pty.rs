//! `ommd` running on a pseudo terminal (SA-352).

#[path = "../common/pty.rs"]
mod common;

use super::{Killed, DEADLINE};
use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Pty {
    child: Killed,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Pty {
    pub(super) fn spawn(mut cmd: Command) -> Self {
        let (master, slave) = common::open(None);
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid and ioctl are async-signal-safe; fd 0 is the slave.
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = Killed(cmd.spawn().unwrap());
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        Self { child, master, out }
    }

    pub fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// Everything printed so far.
    pub fn output(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned()
    }

    /// Wait until the output contains `needle` at least `count` times.
    pub fn wait_for(&self, needle: &str, count: usize) {
        let started = Instant::now();
        loop {
            let screen = String::from_utf8_lossy(&self.out.lock().unwrap()).into_owned();
            if screen.matches(needle).count() >= count {
                return;
            }
            assert!(started.elapsed() < DEADLINE, "no {needle:?} (x{count}) in:\n{screen}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Wait until the process ends successfully; returns how long that took.
    pub fn wait_exit(&mut self) -> Duration {
        let started = Instant::now();
        loop {
            if let Some(status) = self.child.0.try_wait().unwrap() {
                assert!(status.success(), "{status}");
                return started.elapsed();
            }
            assert!(started.elapsed() < DEADLINE, "ommd did not exit");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
