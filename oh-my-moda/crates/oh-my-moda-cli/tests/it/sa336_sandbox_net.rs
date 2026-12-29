//! SA-336（REQ-073 FR-073-03、FR-073-10）端到端：Bash 命令的網路只能經 ommd 的 proxy，Unix socket 預設擋下。
//!
//! 以測試行程內的 127.0.0.1 stub 計數：stub 收到 0 次的每個斷言，都有同一命令在允許後收到 1 次的對照組。
//! 只連本機 stub，不連外部主機。bwrap 無法使用時印出 `SKIPPED（未驗證）` 與原因，不代表通過；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。`socat` 不需要（SA-336，pm 裁決）。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Run};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::net::UnixListener;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use crate::sa314_support;

/// `bwrap` 能否建立沙箱（與產品的 `availability.rs` 條件相同）。
fn probe_bwrap() -> Result<(), String> {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => Err(format!("bwrap 無法使用：{e}")),
    }
}

fn available(test: &str) -> bool {
    let Err(reason) = probe_bwrap() else { return true };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("SKIPPED（未驗證）{test}：{reason}\n").as_bytes());
    false
}

macro_rules! require_bwrap {
    ($name:literal) => {
        if !available($name) {
            return;
        }
    };
}

/// 本機 HTTP stub：每個連線計數一次，回應 200。
struct Stub {
    port: u16,
    hits: Arc<AtomicUsize>,
}

fn stub() -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            counter.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi");
        }
    });
    Stub { port, hits }
}

fn env(sandbox: Value, permissions: Value) -> Env {
    Env::new()
        .setting("sandbox", sandbox)
        .setting("permissions", permissions)
        .var("OMMD_TRUST_WORKSPACE", "1")
}

fn allow_bash() -> Value {
    json!({"allow": ["Bash"]})
}

fn bypass() -> Value {
    json!({"allow": ["Bash"], "defaultMode": "bypassPermissions"})
}

fn run(env: &Env, commands: &[String]) -> Run {
    env.print(&[], commands.iter().map(|c| bash(c)).collect())
}

/// `curl` 經 proxy 連到本機 stub（`--noproxy ''` 讓 127.0.0.1 也經 proxy），成功輸出 OK，失敗輸出 FAIL。
fn curl_stub(port: u16) -> String {
    format!("curl --noproxy '' -s -m 5 http://127.0.0.1:{port}/ >/dev/null && echo OK || echo FAIL")
}

fn text(run: &Run, i: usize) -> String {
    run.result(i).0
}

// ---- AC-073-02：依權限模式處理未列入的主機 ----

/// AC-073-02：除 bypassPermissions 外，未列入的主機一律拒絕，stub 收到 0 次。
/// 若模式使命令根本不執行（例如 plan），不以「網路被擋」計算，只要求命令沒有連上。
#[test]
fn unlisted_host_is_refused_in_every_non_bypass_mode() {
    require_bwrap!("unlisted_host_is_refused_in_every_non_bypass_mode");
    for mode in ["default", "acceptEdits", "plan", "dontAsk", "auto"] {
        let s = stub();
        let perms = json!({"allow": ["Bash"], "defaultMode": mode});
        let out = run(&env(json!({"enabled": true}), perms), &[curl_stub(s.port)]);
        let t = text(&out, 0);
        if t.contains("沙箱網路擋下") {
            assert!(t.contains("FAIL") && t.contains("sandbox.network.allowedDomains"), "{mode}: {t}");
        } else {
            assert!(!t.contains("OK"), "{mode}：命令未執行時也不得連上：{t}");
        }
        assert_eq!(s.hits.load(Ordering::SeqCst), 0, "{mode}：stub 不應收到請求");
    }
}

#[test]
fn listed_host_is_allowed_in_default_mode() {
    require_bwrap!("listed_host_is_allowed_in_default_mode");
    let s = stub();
    // 對照組：同一命令在列入允許清單後收到 1 次。
    let listed = run(&env(json!({"enabled": true, "network": {"allowedDomains": ["127.0.0.1"]}}), allow_bash()), &[curl_stub(s.port)]);
    assert!(text(&listed, 0).contains("OK"), "{}", text(&listed, 0));
    assert_eq!(s.hits.load(Ordering::SeqCst), 1, "對照組");
}

#[test]
fn bypass_permissions_connects_to_unlisted_host() {
    require_bwrap!("bypass_permissions_connects_to_unlisted_host");
    let s = stub();
    let out = run(&env(json!({"enabled": true}), bypass()), &[curl_stub(s.port)]);
    assert!(text(&out, 0).contains("OK"), "{}", text(&out, 0));
    assert_eq!(s.hits.load(Ordering::SeqCst), 1);
}

#[test]
fn strict_allowlist_refuses_under_bypass_with_its_own_reason() {
    require_bwrap!("strict_allowlist_refuses_under_bypass_with_its_own_reason");
    let s = stub();
    let out = run(&env(json!({"enabled": true, "network": {"strictAllowlist": true}}), bypass()), &[curl_stub(s.port)]);
    assert!(text(&out, 0).contains("FAIL"), "{}", text(&out, 0));
    assert!(text(&out, 0).contains("sandbox.network.strictAllowlist"), "{}", text(&out, 0));
    assert_eq!(s.hits.load(Ordering::SeqCst), 0);
}

#[test]
fn denied_domain_refuses_even_when_listed_and_names_its_reason() {
    require_bwrap!("denied_domain_refuses_even_when_listed_and_names_its_reason");
    let s = stub();
    let sandbox = json!({"enabled": true, "network": {"allowedDomains": ["127.0.0.1"], "deniedDomains": ["127.0.0.1"]}});
    let out = run(&env(sandbox, bypass()), &[curl_stub(s.port)]);
    assert!(text(&out, 0).contains("FAIL"), "{}", text(&out, 0));
    assert!(text(&out, 0).contains("sandbox.network.deniedDomains"), "{}", text(&out, 0));
    assert_eq!(s.hits.load(Ordering::SeqCst), 0);
}

/// AC-073-06（網路部分）：`sandbox.enabled: false` 時，未列入的主機照常連線。
#[test]
fn disabled_sandbox_does_not_restrict_network() {
    require_bwrap!("disabled_sandbox_does_not_restrict_network");
    let s = stub();
    let out = run(&env(json!({"enabled": false}), allow_bash()), &[curl_stub(s.port)]);
    assert!(text(&out, 0).contains("OK"), "{}", text(&out, 0));
    assert_eq!(s.hits.load(Ordering::SeqCst), 1);
}

/// AC-073-02 間接連線：python 直接開 socket 不經 proxy，即使 bypassPermissions 也連不到（netns 內沒有外部路由）；
/// `env curl` 在預設模式下經 proxy 同樣被擋。
#[test]
fn direct_socket_bypassing_the_proxy_fails_even_under_bypass() {
    require_bwrap!("direct_socket_bypassing_the_proxy_fails_even_under_bypass");
    let s = stub();
    let direct = format!("python3 -c \"import socket; socket.create_connection(('127.0.0.1', {}), timeout=3)\" && echo OK || echo FAIL", s.port);
    let out = run(&env(json!({"enabled": true}), bypass()), &[direct]);
    assert!(text(&out, 0).contains("FAIL"), "直接連線應失敗：{}", text(&out, 0));
    assert_eq!(s.hits.load(Ordering::SeqCst), 0, "直接連線不得到達 stub");
    let env_curl = format!("env curl --noproxy '' -s -m 5 http://127.0.0.1:{}/ >/dev/null && echo OK || echo FAIL", s.port);
    let out = run(&env(json!({"enabled": true}), allow_bash()), &[env_curl]);
    assert!(text(&out, 0).contains("FAIL"), "env curl 在預設模式應被擋：{}", text(&out, 0));
    assert_eq!(s.hits.load(Ordering::SeqCst), 0, "env curl 不得到達 stub");
    // 對照組：同一 python 命令在沙箱外成功。
    let outside = Command::new("python3").args(["-c", &format!("import socket; socket.create_connection(('127.0.0.1', {}), timeout=3)", s.port)]).status().unwrap();
    assert!(outside.success());
    assert_eq!(s.hits.load(Ordering::SeqCst), 1, "對照組：沙箱外直接連線到達 stub");
}

/// AC-073-02 管線：同一連線送兩個不同主機的請求，第二個不得送達（proxy 只處理一個請求）。
#[test]
fn pipelined_second_host_never_reaches_the_network() {
    require_bwrap!("pipelined_second_host_never_reaches_the_network");
    let s = stub();
    let script = format!(
        "python3 - <<'PY'\n\
import os, socket\n\
from urllib.parse import urlparse\n\
p = urlparse(os.environ['HTTP_PROXY'])\n\
c = socket.create_connection((p.hostname, p.port), timeout=5)\n\
c.sendall(b'GET http://127.0.0.1:{port}/a HTTP/1.1\\r\\nHost: 127.0.0.1\\r\\n\\r\\nGET http://evil.test/b HTTP/1.1\\r\\nHost: evil.test\\r\\n\\r\\n')\n\
data = b''\n\
while True:\n\
    chunk = c.recv(65536)\n\
    if not chunk:\n\
        break\n\
    data += chunk\n\
print('responses', data.count(b'HTTP/1.1 '))\n\
PY",
        port = s.port
    );
    let out = run(&env(json!({"enabled": true, "network": {"allowedDomains": ["127.0.0.1"]}}), allow_bash()), &[script]);
    assert!(text(&out, 0).contains("responses 1"), "只能有一個回應：{}", text(&out, 0));
    assert_eq!(s.hits.load(Ordering::SeqCst), 1, "只有第一個請求到達 stub");
}

// ---- AC-073-10～12：Unix socket ----

/// 在工作目錄建立 Unix socket stub（測試行程內），計算收到的連線數。
fn unix_stub(dir: &std::path::Path) -> (std::path::PathBuf, Arc<AtomicUsize>) {
    let path = dir.join("s.sock");
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            counter.fetch_add(1, Ordering::SeqCst);
            drop(stream);
        }
    });
    (path, hits)
}

fn unix_connect(path: &std::path::Path) -> String {
    format!(
        "python3 -c \"import socket; s = socket.socket(socket.AF_UNIX); s.settimeout(3); s.connect('{}')\" && echo OK || echo FAIL",
        path.display()
    )
}

#[test]
fn unix_sockets_are_refused_by_default_and_allowed_by_allow_all() {
    require_bwrap!("unix_sockets_are_refused_by_default_and_allowed_by_allow_all");
    let env_default = env(json!({"enabled": true}), allow_bash());
    let (path, hits) = unix_stub(&env_default.at("work"));
    let out = run(&env_default, &[unix_connect(&path)]);
    assert!(text(&out, 0).contains("FAIL"), "{}", text(&out, 0));
    assert_eq!(hits.load(Ordering::SeqCst), 0);

    // 對照組：沙箱外連得到。
    let outside = Command::new("python3")
        .args(["-c", &format!("import socket; s = socket.socket(socket.AF_UNIX); s.connect('{}')", path.display())])
        .status()
        .unwrap();
    assert!(outside.success());
    assert_eq!(hits.load(Ordering::SeqCst), 1, "對照組：沙箱外連線");

    // allowAllUnixSockets 放行，但檔案寫入仍受限（AC-073-11）。
    let env_all = env(json!({"enabled": true, "network": {"allowAllUnixSockets": true}}), allow_bash());
    let (path2, hits2) = unix_stub(&env_all.at("work"));
    let touch = format!("touch {}/x && echo WROTE || echo DENIED", env_all.at("home").display());
    let out = run(&env_all, &[unix_connect(&path2), touch]);
    assert!(text(&out, 0).contains("OK"), "{}", text(&out, 0));
    assert_eq!(hits2.load(Ordering::SeqCst), 1);
    assert!(text(&out, 1).contains("DENIED"), "allowAllUnixSockets 不放寬檔案寫入：{}", text(&out, 1));
}

/// AC-073-12：沙箱內的 fd 只有標準輸入輸出與 Python 自己的目錄 fd；沒有啟動程式或 listener 的 fd 留下。
#[test]
fn sandbox_has_no_extra_file_descriptors() {
    require_bwrap!("sandbox_has_no_extra_file_descriptors");
    let script = "python3 -c \"import os; print('fds', sorted(int(x) for x in os.listdir('/proc/self/fd')))\"".to_string();
    let out = run(&env(json!({"enabled": true}), allow_bash()), &[script]);
    let line = text(&out, 0);
    let fds = line.lines().find(|l| l.starts_with("fds")).unwrap_or_default().to_string();
    // 3 是 Python 自己開的目錄 fd；其餘都不得存在（啟動程式與 listener 的 fd 已關閉）。
    assert_eq!(fds, "fds [0, 1, 2, 3]", "{line}");
}

#[test]
fn proxy_environment_is_set_inside_the_sandbox() {
    require_bwrap!("proxy_environment_is_set_inside_the_sandbox");
    let out = run(&env(json!({"enabled": true}), allow_bash()), &["echo \"$HTTPS_PROXY|$NO_PROXY\"".to_string()]);
    let line = text(&out, 0);
    assert!(line.contains("http://127.0.0.1:"), "{line}");
    assert!(line.contains("localhost,127.0.0.1,::1"), "{line}");
}

/// NFR-073-01 的量測方法（筆記 docs/notes/swe/SA-336.md）：以 `ommd -p` 執行 N 次 `true`，比較
/// `sandbox.enabled` 為 true 與 false 的中位數，差值即每命令的額外時間（含 bwrap，另列）。
/// 只在需要量測時執行：`cargo test … sa336_overhead -- --ignored --nocapture`。
#[test]
#[ignore = "量測用，不列入一般測試"]
fn sa336_overhead() {
    require_bwrap!("sa336_overhead");
    let mut times = [Vec::new(), Vec::new()];
    for round in 0..20 {
        for (i, enabled) in [false, true].into_iter().enumerate() {
            let e = env(json!({"enabled": enabled}), allow_bash());
            let start = std::time::Instant::now();
            let out = run(&e, &["true".to_string()]);
            times[i].push(start.elapsed().as_secs_f64() * 1000.0);
            assert!(!out.result(0).1, "round {round}");
        }
    }
    for t in times.iter_mut() {
        t.sort_by(f64::total_cmp);
    }
    let [off, on] = times;
    println!("整個 ommd -p 命令：中位數 {:.1} → {:.1} ms（差 {:.1} ms）", off[10], on[10], on[10] - off[10]);
}
