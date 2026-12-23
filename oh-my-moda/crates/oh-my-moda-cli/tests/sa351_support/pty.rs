//! `ommd` running on a pseudo terminal.

use super::{Killed, DEADLINE};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Pty {
    _child: Killed,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Pty {
    pub(super) fn spawn(mut cmd: Command) -> Self {
        let (mut master, mut slave) = (0, 0);
        // SAFETY: openpty fills in two valid descriptors, each owned by one File.
        let (master, slave) = unsafe {
            let null = std::ptr::null_mut::<libc::c_void>();
            assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), null.cast()), 0);
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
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
        Self { _child: child, master, out }
    }

    pub fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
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
}
