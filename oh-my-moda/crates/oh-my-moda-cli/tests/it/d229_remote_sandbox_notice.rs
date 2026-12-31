//! D-229（REQ-073 AC-073-08）：`--remote-control` 伺服器也印出沙箱不可用的警告，並遵守 `failIfUnavailable`。
#![cfg(target_os = "linux")]

use crate::sa314_support::{wait_for, Env};
use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Stdio};

const NOTICE: &str = "NO sandbox and NO path isolation";
const LISTENING: &str = "Remote control server listening";

/// 執行中的伺服器；drop 時終止。
struct Server {
    env: Env,
    addr: String,
    child: Child,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    /// `bwrap` 換成以 `status` 結束的替身，結果不受機器上有沒有安裝影響。
    fn spawn(sandbox: Value, status: i32) -> Self {
        let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
        let env = Env::new().setting("sandbox", sandbox);
        for dir in ["bin", "log"] {
            std::fs::create_dir_all(env.at(dir)).unwrap();
        }
        let bwrap = env.at("bin/bwrap");
        std::fs::write(&bwrap, format!("#!/bin/sh\nexit {status}\n")).unwrap();
        std::fs::set_permissions(&bwrap, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!("{}:{}", env.at("bin").display(), std::env::var("PATH").unwrap());
        let child = env
            .command(&["--remote-control"], 9)
            .env("PATH", path)
            .env("OMMD_REMOTE_KEYS", "d229-fake-key")
            .env("OMMD_REMOTE_BIND", &addr)
            .stdin(Stdio::null())
            .stdout(File::create(env.at("log/stdout")).unwrap())
            .stderr(File::create(env.at("log/stderr")).unwrap())
            .spawn()
            .unwrap();
        Self { env, addr, child }
    }

    /// 啟動並等到開始監聽。
    fn start(sandbox: Value, status: i32) -> Self {
        let mut server = Self::spawn(sandbox, status);
        wait_for("伺服器開始監聽", || {
            if let Some(exit) = server.child.try_wait().unwrap() {
                panic!("伺服器已結束（{exit}）：{}", server.log("stderr"));
            }
            server.log("stdout").contains(LISTENING).then_some(())
        });
        server
    }

    fn log(&self, name: &str) -> String {
        std::fs::read_to_string(self.env.at("log").join(name)).unwrap_or_default()
    }

    fn notices(&self) -> usize {
        self.log("stderr").matches(NOTICE).count()
    }

    /// 通過驗證後立即結束輸入；讀到連線關閉時，伺服器已載入設定並處理完這個連線。
    fn connect(&self) {
        let mut stream = TcpStream::connect(&self.addr).unwrap();
        stream.write_all(b"AUTH d229-fake-key\n").unwrap();
        stream.shutdown(Shutdown::Write).unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("OK "), "{reply}");
    }
}

#[test]
fn warns_once_before_any_connection() {
    let server = Server::start(json!({"enabled": true}), 1);
    assert_eq!(server.notices(), 1, "{}", server.log("stderr"));
    server.connect();
    server.connect();
    assert_eq!(server.notices(), 1, "{}", server.log("stderr"));
}

/// 沙箱可用時不警告，`failIfUnavailable` 也不妨礙啟動。
#[test]
fn usable_sandbox_starts_without_a_warning() {
    let server = Server::start(json!({"enabled": true, "failIfUnavailable": true}), 0);
    server.connect();
    assert_eq!(server.notices(), 0, "{}", server.log("stderr"));
}

#[test]
fn warns_when_enabled_after_start() {
    let server = Server::start(json!({"enabled": false, "failIfUnavailable": true}), 1);
    server.connect();
    assert_eq!(server.notices(), 0, "{}", server.log("stderr"));
    let settings = json!({"sandbox": {"enabled": true}});
    std::fs::write(server.env.at("home/.ommd/settings.json"), settings.to_string()).unwrap();
    server.connect();
    assert_eq!(server.notices(), 1, "{}", server.log("stderr"));
}

#[test]
fn fail_if_unavailable_refuses_to_listen() {
    let mut server = Server::spawn(json!({"enabled": true, "failIfUnavailable": true}), 1);
    let exit = wait_for("伺服器結束", || server.child.try_wait().unwrap());
    let stderr = server.log("stderr");
    assert_eq!(exit.code(), Some(1), "{stderr}");
    assert!(stderr.contains("sandbox.failIfUnavailable") && !stderr.contains(NOTICE), "{stderr}");
    assert!(!server.log("stdout").contains(LISTENING), "{}", server.log("stdout"));
}
