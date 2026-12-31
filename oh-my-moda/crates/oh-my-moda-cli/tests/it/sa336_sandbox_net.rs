//! SA-336（REQ-073 FR-073-03、FR-073-10）端到端：Bash 命令的網路只能經 ommd 的 proxy，Unix socket 預設擋下。
//!
//! 以測試行程內的 127.0.0.1 stub 計數：stub 收到 0 次的每個斷言，都有同一命令在允許後收到 1 次的對照組。
//! 只連本機 stub，不連外部主機。bwrap 無法使用時印出 `SKIPPED（未驗證）` 與原因，不代表通過；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。`socat` 不需要（SA-336，pm 裁決）。
//!
//! 文字斷言一律用 `must_contain`：失敗時以 `assert_eq!` 印出實際輸出（GitHub 日誌只保留 left／right 行）。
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

pub(crate) fn available(test: &str) -> bool {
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
pub(crate) struct Stub {
    pub(crate) port: u16,
    hits: Arc<AtomicUsize>,
}

pub(crate) fn stub() -> Stub {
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

fn hits(s: &Stub) -> usize {
    s.hits.load(Ordering::SeqCst)
}

pub(crate) fn env(sandbox: Value, permissions: Value) -> Env {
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

pub(crate) fn mode(name: &str) -> Value {
    json!({"allow": ["Bash"], "defaultMode": name})
}

pub(crate) fn run(env: &Env, commands: &[String]) -> Run {
    env.print(&[], commands.iter().map(|c| bash(c)).collect())
}

/// `curl` 經 proxy 連到本機 stub（`--noproxy ''` 讓 127.0.0.1 也經 proxy），成功輸出 OK，失敗輸出 FAIL。
/// `-f` 讓 HTTP 4xx／5xx（proxy 的 403）以非零結束；沒有它，403 會被當成成功（GitHub 實跑確認的測試錯誤）。
fn curl_stub(port: u16) -> String {
    format!("curl -f --noproxy '' -s -m 5 http://127.0.0.1:{port}/ >/dev/null && echo OK || echo FAIL")
}

pub(crate) fn text(run: &Run, i: usize) -> String {
    run.result(i).0
}

/// 工具結果必須含 `needle`；不含時以 `assert_eq!` 印出實際輸出（前 240 字元）。
pub(crate) fn must_contain(t: &str, needle: &str) {
    if !t.contains(needle) {
        let shown: String = t.chars().take(240).collect();
        assert_eq!(shown, format!("<應含 {needle}>"), "工具結果不含預期文字");
    }
}

/// 工具結果不得含 `needle`。
fn must_not_contain(t: &str, needle: &str) {
    if t.contains(needle) {
        let shown: String = t.chars().take(240).collect();
        assert_eq!(shown, format!("<不應含 {needle}>"), "工具結果含有不應出現的文字");
    }
}

/// 計數必須等於 `want`；不等時以 `assert_eq!` 印出兩邊的值。
pub(crate) fn must_hits(s: &Stub, want: usize, what: &str) {
    assert_eq!(hits(s), want, "{what}");
}

// ---- AC-073-02：依權限模式處理未列入的主機 ----

/// AC-073-02：`default`、`acceptEdits`、`dontAsk` 的命令會執行，未列入的主機被網路規則擋下，stub 收到 0 次。
#[test]
fn unlisted_host_is_refused_in_default_acceptedits_and_dontask() {
    require_bwrap!("unlisted_host_is_refused_in_default_acceptedits_and_dontask");
    for name in ["default", "acceptEdits", "dontAsk"] {
        let s = stub();
        let out = run(&env(json!({"enabled": true}), mode(name)), &[curl_stub(s.port)]);
        let t = text(&out, 0);
        must_contain(&t, "沙箱網路擋下");
        must_contain(&t, "FAIL");
        must_contain(&t, "sandbox.network.allowedDomains");
        must_hits(&s, 0, name);
    }
}

/// plan 模式。目前 `-p` 的 plan 模式仍會執行有 allow 規則的命令（既有缺陷，另有缺陷單
/// handoff/PLAN-mode-run-path-pm.md，不是預期行為）。這裡斷言的是網路規則的結果：命令執行了，未列入的主機被擋下。
/// 修正後若命令不再執行，更新這個測試。
#[test]
fn plan_mode_runs_the_command_and_refuses_unlisted_host() {
    require_bwrap!("plan_mode_runs_the_command_and_refuses_unlisted_host");
    let s = stub();
    let out = run(&env(json!({"enabled": true}), mode("plan")), &[curl_stub(s.port)]);
    let t = text(&out, 0);
    must_contain(&t, "沙箱網路擋下");
    must_contain(&t, "FAIL");
    must_hits(&s, 0, "plan");
}

/// auto 模式：未列入的主機由分類器判斷，測試端點一律回 allow。拒絕與失敗見 `sa336_network_rules`。
#[test]
fn auto_mode_lets_the_classifier_decide_unlisted_hosts() {
    require_bwrap!("auto_mode_lets_the_classifier_decide_unlisted_hosts");
    let s = stub();
    let out = run(&env(json!({"enabled": true}), mode("auto")), &[curl_stub(s.port)]);
    let t = text(&out, 0);
    must_contain(&t, "OK");
    must_hits(&s, 1, "auto：分類器允許未列入主機，stub 收到 1 次");
}

#[test]
fn listed_host_is_allowed_in_default_mode() {
    require_bwrap!("listed_host_is_allowed_in_default_mode");
    let s = stub();
    // 對照組：同一命令在列入允許清單後收到 1 次。
    let out = run(&env(json!({"enabled": true, "network": {"allowedDomains": ["127.0.0.1"]}}), allow_bash()), &[curl_stub(s.port)]);
    must_contain(&text(&out, 0), "OK");
    must_hits(&s, 1, "對照組");
}

#[test]
fn bypass_permissions_connects_to_unlisted_host() {
    require_bwrap!("bypass_permissions_connects_to_unlisted_host");
    let s = stub();
    let out = run(&env(json!({"enabled": true}), bypass()), &[curl_stub(s.port)]);
    must_contain(&text(&out, 0), "OK");
    must_hits(&s, 1, "bypassPermissions");
}

#[test]
fn strict_allowlist_refuses_under_bypass_with_its_own_reason() {
    require_bwrap!("strict_allowlist_refuses_under_bypass_with_its_own_reason");
    let s = stub();
    let out = run(&env(json!({"enabled": true, "network": {"strictAllowlist": true}}), bypass()), &[curl_stub(s.port)]);
    let t = text(&out, 0);
    must_contain(&t, "FAIL");
    must_contain(&t, "sandbox.network.strictAllowlist");
    must_hits(&s, 0, "strictAllowlist");
}

#[test]
fn denied_domain_refuses_even_when_listed_and_names_its_reason() {
    require_bwrap!("denied_domain_refuses_even_when_listed_and_names_its_reason");
    let s = stub();
    let sandbox = json!({"enabled": true, "network": {"allowedDomains": ["127.0.0.1"], "deniedDomains": ["127.0.0.1"]}});
    let out = run(&env(sandbox, bypass()), &[curl_stub(s.port)]);
    let t = text(&out, 0);
    must_contain(&t, "FAIL");
    must_contain(&t, "sandbox.network.deniedDomains");
    must_hits(&s, 0, "deniedDomains");
}

/// AC-073-06（網路部分）：`sandbox.enabled: false` 時，未列入的主機照常連線。
#[test]
fn disabled_sandbox_does_not_restrict_network() {
    require_bwrap!("disabled_sandbox_does_not_restrict_network");
    let s = stub();
    let out = run(&env(json!({"enabled": false}), allow_bash()), &[curl_stub(s.port)]);
    must_contain(&text(&out, 0), "OK");
    must_hits(&s, 1, "停用沙箱");
}

/// AC-073-02 間接連線：python 直接開 socket 不經 proxy，即使 bypassPermissions 也連不到（netns 內沒有外部路由）；
/// `env curl` 在預設模式下經 proxy 同樣被擋。
#[test]
fn direct_socket_bypassing_the_proxy_fails_even_under_bypass() {
    require_bwrap!("direct_socket_bypassing_the_proxy_fails_even_under_bypass");
    let s = stub();
    let direct = format!("python3 -c \"import socket; socket.create_connection(('127.0.0.1', {}), timeout=3)\" && echo OK || echo FAIL", s.port);
    let out = run(&env(json!({"enabled": true}), bypass()), &[direct]);
    must_contain(&text(&out, 0), "FAIL");
    must_hits(&s, 0, "直接 socket");
    let env_curl = format!("env curl -f --noproxy '' -s -m 5 http://127.0.0.1:{}/ >/dev/null && echo OK || echo FAIL", s.port);
    let out = run(&env(json!({"enabled": true}), allow_bash()), &[env_curl]);
    must_contain(&text(&out, 0), "FAIL");
    must_hits(&s, 0, "env curl");
    // 對照組：同一 python 命令在沙箱外成功。
    let outside = Command::new("python3").args(["-c", &format!("import socket; socket.create_connection(('127.0.0.1', {}), timeout=3)", s.port)]).status().unwrap();
    assert!(outside.success());
    wait_for_hits(&s.hits, 1);
}

/// AC-073-02 管線：同一連線送兩個不同主機的請求，第二個不得送達（proxy 只處理一個請求）。
#[test]
fn pipelined_second_host_never_reaches_the_network() {
    require_bwrap!("pipelined_second_host_never_reaches_the_network");
    let s = stub();
    // 腳本不用 `\` 續行：Rust 字串的續行會吃掉下一行的縮排（GitHub 實跑：IndentationError）。
    let body = concat!(
        "import os, socket\n",
        "from urllib.parse import urlparse\n",
        "p = urlparse(os.environ['HTTP_PROXY'])\n",
        "c = socket.create_connection((p.hostname, p.port), timeout=5)\n",
        "c.sendall(b'GET http://127.0.0.1:PORT/a HTTP/1.1\\r\\nHost: 127.0.0.1\\r\\n\\r\\n",
        "GET http://evil.test/b HTTP/1.1\\r\\nHost: evil.test\\r\\n\\r\\n')\n",
        "data = b''\n",
        "while True:\n",
        "    chunk = c.recv(65536)\n",
        "    if not chunk:\n",
        "        break\n",
        "    data += chunk\n",
        "print('responses', data.count(b'HTTP/1.1 '))\n",
    );
    let script = format!("python3 - <<'PY'\n{}PY", body.replace("PORT", &s.port.to_string()));
    let out = run(&env(json!({"enabled": true, "network": {"allowedDomains": ["127.0.0.1"]}}), allow_bash()), &[script]);
    must_contain(&text(&out, 0), "responses 1");
    must_hits(&s, 1, "只有第一個請求到達 stub");
}

// ---- AC-073-10～12：Unix socket ----

/// 等待計數達到 `want`（最多 5 秒）；達不到時以 `assert_eq!` 印出實際值。
fn wait_for_hits(counter: &AtomicUsize, want: usize) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while counter.load(Ordering::SeqCst) < want && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(counter.load(Ordering::SeqCst), want, "等待 stub 收到連線");
}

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
    let (path, hits_unix) = unix_stub(&env_default.at("work"));
    let out = run(&env_default, &[unix_connect(&path)]);
    must_contain(&text(&out, 0), "FAIL");
    assert_eq!(hits_unix.load(Ordering::SeqCst), 0, "預設擋下");

    // 對照組：沙箱外連得到。計數在 stub 執行緒 accept 之後才增加，所以等待而不是立即比較。
    let outside = Command::new("python3")
        .args(["-c", &format!("import socket; s = socket.socket(socket.AF_UNIX); s.connect('{}')", path.display())])
        .status()
        .unwrap();
    assert!(outside.success());
    wait_for_hits(&hits_unix, 1);

    // allowAllUnixSockets 放行，但檔案寫入仍受限（AC-073-11）。
    let env_all = env(json!({"enabled": true, "network": {"allowAllUnixSockets": true}}), allow_bash());
    let (path2, hits2) = unix_stub(&env_all.at("work"));
    let touch = format!("touch {}/x && echo WROTE || echo DENIED", env_all.at("home").display());
    let out = run(&env_all, &[unix_connect(&path2), touch]);
    must_contain(&text(&out, 0), "OK");
    wait_for_hits(&hits2, 1);
    must_contain(&text(&out, 1), "DENIED");
}

/// AC-073-12：沙箱內的 fd 只有標準輸入輸出與 Python 自己的目錄 fd；沒有啟動程式、bwrap 或 listener 的 fd 留下。
#[test]
fn sandbox_has_no_extra_file_descriptors() {
    require_bwrap!("sandbox_has_no_extra_file_descriptors");
    let script = "python3 -c \"import os; print('fds', sorted(int(x) for x in os.listdir('/proc/self/fd')))\"".to_string();
    let out = run(&env(json!({"enabled": true}), allow_bash()), &[script]);
    let t = text(&out, 0);
    // 工具結果是 JSON；fd 清單以 `fds [...]` 出現在 stdout 中。
    let fds = t.split("fds ").nth(1).and_then(|r| r.split(']').next()).map(|r| format!("fds {r}]")).unwrap_or_default();
    assert_eq!(fds, "fds [0, 1, 2, 3]", "{t}");
}

#[test]
fn proxy_environment_is_set_inside_the_sandbox() {
    require_bwrap!("proxy_environment_is_set_inside_the_sandbox");
    let out = run(&env(json!({"enabled": true}), allow_bash()), &["echo \"$HTTPS_PROXY|$NO_PROXY\"".to_string()]);
    let t = text(&out, 0);
    must_contain(&t, "http://127.0.0.1:");
    must_contain(&t, "localhost,127.0.0.1,::1");
}

/// NFR-073-01 的量測方法（筆記 docs/notes/swe/SA-336.md）：以 `ommd -p` 執行 N 次 `true`，比較
/// `sandbox.enabled` 為 true 與 false 的中位數，差值即每命令的額外時間（含 bwrap，另列）。
/// 只在需要量測時執行：`cargo test … sa336_overhead -- --ignored --nocapture`。
#[test]
#[ignore = "量測用，不列入一般測試"]
fn sa336_overhead() {
    require_bwrap!("sa336_overhead");
    let mut times = [Vec::new(), Vec::new()];
    for _ in 0..20 {
        for (i, enabled) in [false, true].into_iter().enumerate() {
            let e = env(json!({"enabled": enabled}), allow_bash());
            let start = std::time::Instant::now();
            let out = run(&e, &["true".to_string()]);
            times[i].push(start.elapsed().as_secs_f64() * 1000.0);
            // 命令失敗（例如沙箱啟動失敗）的時間不是量測值；每次都要確認 true 成功。
            let (text, is_error) = out.result(0);
            assert!(!is_error, "true 應成功（sandbox.enabled={enabled}）：{text}");
        }
    }
    for t in times.iter_mut() {
        t.sort_by(f64::total_cmp);
    }
    let [off, on] = times;
    println!("整個 ommd -p 命令：中位數 {:.1} → {:.1} ms（差 {:.1} ms）", off[10], on[10], on[10] - off[10]);
}
