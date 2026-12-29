//! 啟動程式的單元測試（SA-336 裁決 2）：fd 傳送、啟動程式失敗的快速回報、逾時。

use super::*;
use std::net::TcpStream;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;

#[test]
fn listener_round_trips_over_socketpair() {
    let (a, b) = UnixStream::pair().expect("socketpair");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    send_listener(a.as_raw_fd(), listener.as_raw_fd()).expect("送出");
    // 用一個永不就緒的 fd 當作 pidfd：另一端仍開著、沒有資料
    let (quiet_r, _quiet_w) = std::io::pipe().expect("pipe");
    let received = receive(&OwnedFd::from(b), quiet_r.as_fd(), Duration::from_secs(5)).expect("接收");
    let got = TcpListener::from(received);
    assert_eq!(got.local_addr().expect("addr").port(), port, "收到的是同一個 listener");
    assert!(TcpStream::connect(("127.0.0.1", port)).is_ok(), "收到的 listener 可以 accept");
}

#[test]
fn launcher_exit_is_reported_immediately_not_after_timeout() {
    // 啟動程式在傳回 listener 前就結束：pidfd 先就緒，應在遠小於逾時的時間內回錯誤。
    let (sock_r, _sock_w) = UnixStream::pair().expect("socketpair");
    let (pidfd_r, pidfd_w) = std::io::pipe().expect("pipe");
    drop(pidfd_w);
    let start = std::time::Instant::now();
    let err = receive(&OwnedFd::from(sock_r), pidfd_r.as_fd(), Duration::from_secs(10)).expect_err("應失敗");
    assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
    assert!(err.to_string().contains("結束"), "{err}");
}

#[test]
fn receive_times_out_when_nothing_arrives() {
    let (sock_r, _sock_w) = UnixStream::pair().expect("socketpair");
    let (pidfd_r, _pidfd_w) = std::io::pipe().expect("pipe");
    let err = receive(&OwnedFd::from(sock_r), pidfd_r.as_fd(), Duration::from_millis(50)).expect_err("應逾時");
    assert_eq!(err.kind(), io::ErrorKind::TimedOut);
}

#[test]
fn closed_socket_without_fd_is_an_error() {
    let (sock_r, sock_w) = UnixStream::pair().expect("socketpair");
    drop(sock_w); // 對端關閉，沒有任何資料
    let (pidfd_r, _pidfd_w) = std::io::pipe().expect("pipe");
    let err = receive(&OwnedFd::from(sock_r), pidfd_r.as_fd(), Duration::from_secs(5)).expect_err("應失敗");
    assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);
}

extern "C" fn on_usr1(_: libc::c_int) {}

#[test]
fn receive_survives_signals_while_waiting() {
    // SA-336 審查 4：等待期間的訊號（不設 SA_RESTART）不得讓 receive 失敗。
    // SAFETY: 安裝一個不做事的處理常式；只影響本測試的訊號。
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = on_usr1 as usize as libc::sighandler_t;
        sa.sa_flags = 0;
        libc::sigemptyset(&mut sa.sa_mask);
        libc::sigaction(libc::SIGUSR1, &sa, std::ptr::null_mut());
    }
    let (ours, theirs) = UnixStream::pair().expect("socketpair");
    let (tid_tx, tid_rx) = std::sync::mpsc::channel();
    let receiver = std::thread::spawn(move || {
        // SAFETY: pthread_self 只回傳目前執行緒的 id。
        tid_tx.send(unsafe { libc::pthread_self() }).expect("送出 tid");
        let (pidfd_r, _pidfd_w) = std::io::pipe().expect("pipe");
        receive(&OwnedFd::from(ours), pidfd_r.as_fd(), Duration::from_secs(5))
    });
    let tid = tid_rx.recv().expect("tid");
    for _ in 0..5 {
        // SAFETY: 對仍在執行的測試執行緒送訊號。
        unsafe { libc::pthread_kill(tid, libc::SIGUSR1) };
        std::thread::sleep(Duration::from_millis(20));
    }
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    send_listener(theirs.as_raw_fd(), listener.as_raw_fd()).expect("送出");
    let received = receiver.join().expect("執行緒");
    assert!(received.is_ok(), "{received:?}");
}

#[test]
fn no_proxy_default_covers_sandbox_localhost() {
    assert!(NO_PROXY.split(',').any(|s| s == "localhost"));
    assert!(NO_PROXY.split(',').any(|s| s == "127.0.0.1"));
    assert!(NO_PROXY.split(',').any(|s| s == "::1"));
}
