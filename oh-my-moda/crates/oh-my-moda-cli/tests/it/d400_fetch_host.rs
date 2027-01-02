//! D-400：`webfetch` 的核准選單顯示實際連往的主機。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// 本機的網頁伺服器與它收到的請求數。
fn web() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = stream.read(&mut [0u8; 4096]);
            seen.fetch_add(1, Ordering::SeqCst);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 4\r\nconnection: close\r\n\r\npage");
        }
    });
    (port, hits)
}

/// 走到核准選單；網址帶帳號欄位與埠號。
fn ask(sb: &Sandbox) -> (Tui, Arc<Stub>, Arc<AtomicUsize>) {
    let (web_port, hits) = web();
    let url = format!("http://trusted.example@127.0.0.1:{web_port}/");
    let call = json!({"type": "tool_use", "id": "f1", "name": "webfetch", "input": {"url": url}});
    let (stub, port) = Stub::start(vec![Reply::Sse(vec![call])]);
    let mut tui = Tui::start(sb, port, BAR, &[]);
    tui.send("go\r");
    // 「Fetch」先出現在工具列的 `WebFetch(`，要用只在選單內的字串。
    tui.wait_menu("the model wants to fetch content from", 1);
    assert!(tui.screen().contains("the model wants to fetch content from 127.0.0.1"), "{}", tui.screen());
    (tui, stub, hits)
}

#[test]
fn rejecting_sends_nothing() {
    let sb = Sandbox::new();
    let (mut tui, _stub, hits) = ask(&sb);
    tui.send("\x1b");
    tui.wait_interrupted(1);
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}

#[test]
fn approving_fetches_once() {
    let sb = Sandbox::new();
    let (mut tui, stub, hits) = ask(&sb);
    tui.send("\r");
    tui.wait("工具結果送回模型", || stub.received() == 2);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}
