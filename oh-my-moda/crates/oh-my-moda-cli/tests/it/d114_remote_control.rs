//! D-114（FR-293-18）：`--remote-control` 伺服器在監聽之前判定信任。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::*;
use std::net::{TcpListener, TcpStream};
use crate::d114_support;

fn sandbox() -> (Sandbox, String) {
    let mut sb = Sandbox::new();
    let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
    sb.env("OMMD_REMOTE_KEYS", "d114-fake-key");
    sb.env("OMMD_REMOTE_BIND", &addr);
    (sb, addr)
}

#[test]
fn ac26_without_terminal_nothing_listens() {
    let (sb, addr) = sandbox();
    let r = sb.run(&["--remote-control"]);
    assert_eq!((r.code, r.stderr), (Some(1), no_terminal_text(&sb.path("proj"))));
    assert!(TcpStream::connect(&addr).is_err());
}

#[test]
fn ac26_listens_only_after_yes() {
    let (sb, addr) = sandbox();
    let mut pty = Pty::start(&sb, &["--remote-control"]);
    pty.wait_dialog(DIALOG);
    assert!(TcpStream::connect(&addr).is_err());
    pty.choose_yes();
    pty.wait_text("Remote control server listening");
    assert!(TcpStream::connect(&addr).is_ok());
}
