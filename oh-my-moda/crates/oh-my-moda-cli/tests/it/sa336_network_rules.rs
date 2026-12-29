//! SA-336 整合測試：沙箱網域規則與 auto 模式分類器（REQ-073、FR-073-03、FR-073-10）。
//!
//! 只連本機 stub，不連外部主機。每個「收到 0 次」都有同一命令收到 1 次的對照組。
//! auto 模式下分類器請求由 `Env::print()` 內建的模型 stub 處理（一律回 "allow"），
//! 透過 stub hits 驗證連線是否放行。

#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Run};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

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

/// HTTP stub：每個連線計數一次，回應 200。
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

fn hits(s: &Stub) -> usize {
    s.hits.load(Ordering::SeqCst)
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

fn mode(name: &str) -> Value {
    json!({"allow": ["Bash"], "defaultMode": name})
}

fn run(env: &Env, commands: &[String]) -> Run {
    env.print(&[], commands.iter().map(|c| bash(c)).collect())
}

fn curl_stub(port: u16) -> String {
    format!("curl -f --noproxy '' -s -m 5 http://127.0.0.1:{port}/ >/dev/null && echo OK || echo FAIL")
}

fn text(run: &Run, i: usize) -> String {
    run.result(i).0
}

fn must_contain(t: &str, needle: &str) {
    if !t.contains(needle) {
        let shown: String = t.chars().take(240).collect();
        assert_eq!(shown, format!("<應含 {needle}>"), "工具結果不含預期文字");
    }
}

fn must_not_contain(t: &str, needle: &str) {
    if t.contains(needle) {
        let shown: String = t.chars().take(240).collect();
        assert_eq!(shown, format!("<不應含 {needle}>"), "工具結果含有不應出現的文字");
    }
}

fn must_hits(s: &Stub, want: usize, what: &str) {
    assert_eq!(hits(s), want, "{what}");
}

/// 自訂模型 stub：記錄所有 POST body；分類器請求以 `SandboxNetworkAccess` 名稱區分。
/// `classifier_reply` 決定分類器請求的回覆文字（"allow"/"deny"）。
/// 非分類器請求回 "DONE"，讓 ommd 對話結束。
struct ModelStub {
    port: u16,
    requests: Arc<std::sync::Mutex<Vec<String>>>,
}

fn model_stub(classifier_reply: &str) -> ModelStub {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let reply = classifier_reply.to_string();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (first, body) = read_post(&mut stream);
            sink.lock().unwrap().push(body.clone());
            let is_classifier = body.contains("\"SandboxNetworkAccess\"");
            let (status, out) = if first.starts_with("GET ") {
                ("404 Not Found", "{}".to_string())
            } else if is_classifier {
                let v = json!({"id":"c","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":reply}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}});
                ("200 OK", v.to_string())
            } else {
                let v = json!({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"DONE"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}});
                ("200 OK", v.to_string())
            };
            let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len(), out);
        }
    });
    ModelStub { port, requests }
}

fn read_post(stream: &mut TcpStream) -> (&str, String) {
    let mut reader = std::io::BufReader::new(stream);
    let mut first = String::new();
    let _ = reader.read_line(&mut first);
    let mut len = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; len];
    let _ = reader.read_exact(&mut body);
    (first.trim(), String::from_utf8_lossy(&body).to_string())
}

fn model_requests(s: &ModelStub) -> Vec<String> {
    s.requests.lock().unwrap().clone()
}

fn sandbox_network_requests(s: &ModelStub) -> Vec<String> {
    model_requests(s).into_iter().filter(|b| b.contains("\"SandboxNetworkAccess\"")).collect()
}

/// 以自訂 model stub 執行 ommd：先啟動 stub，再以 `--base-url` 指向它。
fn run_with_stub(env: Env, model_port: u16, commands: &[String]) -> Run {
    let args: Vec<&str> = ["-p", "go", "--base-url", &format!("http://127.0.0.1:{model_port}")]
        .into_iter()
        .collect();
    env.print(&args, commands.iter().map(|c| bash(c)).collect())
}

// ---- 情境 1：default，使用者層 SandboxNetworkAccess(domain:localhost) allow ----

#[test]
fn default_sandbox_network_access_allow_stub_once() {
    require_bwrap!("default_sandbox_network_access_allow_stub_once");
    let s = stub();
    let m = model_stub("allow");
    let out = run_with_stub(
        env(
            json!({"enabled": true}),
            json!({"allow": ["Bash"], "defaultMode": "default", "permissions": {"allow": ["SandboxNetworkAccess(domain:localhost)"]}}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "OK");
    must_hits(&s, 1, "對照組：列入允許規則的主機收到 1 次");
    let _ = m;
}

// ---- 情境 2：default，WebFetch(domain:localhost) allow ----

#[test]
fn default_webfetch_domain_allow_stub_once() {
    require_bwrap!("default_webfetch_domain_allow_stub_once");
    let s = stub();
    let m = model_stub("allow");
    let out = run_with_stub(
        env(
            json!({"enabled": true}),
            json!({"allow": ["Bash"], "defaultMode": "default", "permissions": {"allow": ["WebFetch(domain:localhost)"]}}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "OK");
    must_hits(&s, 1, "對照組：WebFetch(domain:localhost) allow 收到 1 次");
    let _ = m;
}

// ---- 情境 3：allowedDomains 有 localhost，另有 WebFetch(domain:localhost) deny ----

#[test]
fn denied_domain_refuses_even_when_listed() {
    require_bwrap!("denied_domain_refuses_even_when_listed");
    let s = stub();
    let m = model_stub("allow");
    let out = run_with_stub(
        env(
            json!({"enabled": true, "network": {"allowedDomains": ["localhost"], "deniedDomains": ["localhost"]}}),
            json!({"allow": ["Bash"], "defaultMode": "default", "permissions": {"deny": ["WebFetch(domain:localhost)"]}}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "FAIL");
    must_contain(&t, "permissions.deny");
    must_hits(&s, 0, "deny 優先於 allow");
    let _ = m;
}

// ---- 情境 4：bypassPermissions，同 3 的 deny ----

#[test]
fn bypass_permissions_deny_still_refuses() {
    require_bwrap!("bypass_permissions_deny_still_refuses");
    let s = stub();
    let m = model_stub("allow");
    let out = run_with_stub(
        env(
            json!({"enabled": true, "network": {"allowedDomains": ["localhost"], "deniedDomains": ["localhost"]}}),
            json!({"allow": ["Bash"], "defaultMode": "bypassPermissions", "permissions": {"deny": ["WebFetch(domain:localhost)"]}}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "FAIL");
    must_hits(&s, 0, "bypassPermissions 不繞過 deny");
    let _ = m;
}

// ---- 情境 5：規則帶連接埠：相符 1 次；另一個連接埠 0 次 ----

#[test]
fn port_rule_matches_only_matching_port() {
    require_bwrap!("port_rule_matches_only_matching_port");
    let s = stub();
    let m = model_stub("allow");
    let out = run_with_stub(
        env(
            json!({"enabled": true}),
            json!({"allow": ["Bash"], "defaultMode": "default", "permissions": {"allow": ["SandboxNetworkAccess(domain:localhost:8080)"]}}),
        ),
        m.port,
        &[
            format!("curl -f --noproxy '' -s -m 5 http://127.0.0.1:8080/ >/dev/null && echo OK || echo FAIL"),
            format!("curl -f --noproxy '' -s -m 5 http://127.0.0.1:9090/ >/dev/null && echo OK || echo FAIL"),
        ],
    );
    let t0 = text(&out, 0);
    let t1 = text(&out, 1);
    must_contain(&t0, "OK");
    must_contain(&t1, "FAIL");
    must_hits(&s, 1, "相符連接埠 1 次，另一個連接埠 0 次");
    let _ = m;
}

// ---- 情境 6：strictAllowlist 為 true，允許規則只在專案層 → 0 次；使用者層 → 1 次 ----

#[test]
fn strict_allowlist_project_layer_refuses_user_layer_allows() {
    require_bwrap!("strict_allowlist_project_layer_refuses_user_layer_allows");
    let s = stub();
    let m = model_stub("allow");

    // 使用者層 strictAllowlist，沒有使用者層的 allow 網域規則 → 拒絕（0 次）
    let out = run_with_stub(
        env(
            json!({"enabled": true, "network": {"strictAllowlist": true}}),
            json!({"allow": ["Bash"], "defaultMode": "default"}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "FAIL");
    must_contain(&t, "sandbox.network.strictAllowlist");
    must_hits(&s, 0, "無使用者層允許規則時，strictAllowlist 拒絕");
    let _ = m;

    // 對照組：加入使用者層 allowedDomains → 1 次
    let s2 = stub();
    let m2 = model_stub("allow");
    let out2 = run_with_stub(
        env(
            json!({"enabled": true, "network": {"strictAllowlist": true, "allowedDomains": ["localhost"]}}),
            json!({"allow": ["Bash"], "defaultMode": "default"}),
        ),
        m2.port,
        &[curl_stub(s2.port)],
    );
    let t2 = text(&out2, 0);
    must_contain(&t2, "OK");
    must_hits(&s2, 1, "使用者層有允許規則時，1 次");
    let _ = m2;
}

// ---- 情境 7：managed allowManagedDomainsOnly：使用者層規則 0 次；managed 層規則 1 次 ----

#[test]
fn managed_allow_managed_domains_only_user_rules_refused_managed_rules_allowed() {
    require_bwrap!("managed_allow_managed_domains_only_user_rules_refused_managed_rules_allowed");
    let s = stub();
    let m = model_stub("allow");

    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
    std::fs::write(
        home.path().join(".ommd/settings.json"),
        json!({"sandbox": {"enabled": true}, "permissions": {"allow": ["Bash"], "defaultMode": "default"}}).to_string(),
    )
    .unwrap();
    let managed_path = home.path().join("managed.json");
    std::fs::write(
        &managed_path,
        json!({"sandbox": {"network": {"allowManagedDomainsOnly": true}}}).to_string(),
    )
    .unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(["-p", "go", "--base-url", &format!("http://127.0.0.1:{}", m.port)])
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", home.path())
        .env("OMMD_TEST_REGISTRY_ROOT", home.path().join("registry"))
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", m.port))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_TMPDIR", home.path().join("tmp"))
        .env("OMMD_MANAGED_SETTINGS_FILE", &managed_path)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    must_contain(&stdout, "FAIL");
    must_hits(&s, 0, "managed_only，使用者層無規則 → 0 次");
    let _ = m;

    // 對照組：managed 層加入 allowedDomains → 1 次
    let s2 = stub();
    let m2 = model_stub("allow");
    let managed2 = json!({"sandbox": {"network": {"allowManagedDomainsOnly": true, "allowedDomains": ["localhost"]}}});
    std::fs::write(&managed_path, managed2.to_string()).unwrap();
    let out2 = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(["-p", "go", "--base-url", &format!("http://127.0.0.1:{}", m2.port)])
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", home.path())
        .env("OMMD_TEST_REGISTRY_ROOT", home.path().join("registry"))
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", m2.port))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_TMPDIR", home.path().join("tmp"))
        .env("OMMD_MANAGED_SETTINGS_FILE", &managed_path)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    let stdout2 = String::from_utf8_lossy(&out2.stdout).to_string();
    must_contain(&stdout2, "OK");
    must_hits(&s2, 1, "managed 層允許規則 → 1 次");
    let _ = m2;
}

// ---- 情境 8：鎖定成立，專案層 allow 規則 → 0 次；未鎖定 → 1 次 ----

#[test]
fn locked_project_allow_rules_refused() {
    require_bwrap!("locked_project_allow_rules_refused");
    let s = stub();
    let m = model_stub("allow");

    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
    std::fs::create_dir_all(home.path().join("proj/.claude")).unwrap();
    std::fs::write(
        home.path().join("proj/.claude/settings.json"),
        json!({"permissions": {"allow": ["Bash", "SandboxNetworkAccess(domain:localhost)"]}}).to_string(),
    )
    .unwrap();
    std::fs::write(
        home.path().join(".ommd/settings.json"),
        json!({"sandbox": {"enabled": true}, "permissions": {"allow": ["Bash"], "defaultMode": "default"}}).to_string(),
    )
    .unwrap();
    let managed_path = home.path().join("managed.json");
    std::fs::write(
        &managed_path,
        json!({"sandbox": {"enabled": true}, "sandbox_locked": true}).to_string(),
    )
    .unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(["-p", "go", "--base-url", &format!("http://127.0.0.1:{}", m.port)])
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", home.path())
        .env("OMMD_TEST_REGISTRY_ROOT", home.path().join("registry"))
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", m.port))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_TMPDIR", home.path().join("tmp"))
        .env("OMMD_MANAGED_SETTINGS_FILE", &managed_path)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    must_contain(&stdout, "FAIL");
    must_hits(&s, 0, "鎖定成立，專案層允許規則不生效");
    let _ = m;

    // 對照組：未鎖定 → 1 次
    let s2 = stub();
    let m2 = model_stub("allow");
    let managed_unlocked = json!({"sandbox": {"enabled": true}});
    std::fs::write(&managed_path, managed_unlocked.to_string()).unwrap();
    let out2 = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(["-p", "go", "--base-url", &format!("http://127.0.0.1:{}", m2.port)])
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", home.path())
        .env("OMMD_TEST_REGISTRY_ROOT", home.path().join("registry"))
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", m2.port))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_TMPDIR", home.path().join("tmp"))
        .env("OMMD_MANAGED_SETTINGS_FILE", &managed_path)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    let stdout2 = String::from_utf8_lossy(&out2.stdout).to_string();
    must_contain(&stdout2, "OK");
    must_hits(&s2, 1, "未鎖定，專案層允許規則生效");
    let _ = m2;
}

// ---- 情境 9：auto，分類器回允許 ----

#[test]
fn auto_classifier_allows() {
    require_bwrap!("auto_classifier_allows");
    let s = stub();
    let m = model_stub("allow");
    let out = run_with_stub(
        env(
            json!({"enabled": true}),
            json!({"allow": ["Bash"], "defaultMode": "auto"}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "OK");
    must_hits(&s, 1, "分類器允許，stub 收到 1 次");
    let classifier_reqs = sandbox_network_requests(&m);
    assert!(!classifier_reqs.is_empty(), "應有分類器請求：{classifier_reqs:?}");
    let _ = m;
}

// ---- 情境 10：auto，分類器回拒絕 ----

#[test]
fn auto_classifier_denies() {
    require_bwrap!("auto_classifier_denies");
    let s = stub();
    let m = model_stub("deny");
    let out = run_with_stub(
        env(
            json!({"enabled": true}),
            json!({"allow": ["Bash"], "defaultMode": "auto"}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "FAIL");
    must_hits(&s, 0, "分類器拒絕，stub 0 次");
    let _ = m;
}

// ---- 情境 11：auto，分類器回 HTTP 500 ----

#[test]
fn auto_classifier_unavailable_500() {
    require_bwrap!("auto_classifier_unavailable_500");
    let s = stub();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = stream.read(&mut [0u8; 4096]);
            let _ = stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        }
    });

    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(["-p", "go", "--base-url", &format!("http://127.0.0.1:{port}")])
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", tempfile::tempdir().unwrap().path())
        .env("OMMD_TEST_REGISTRY_ROOT", tempfile::tempdir().unwrap().path().join("registry"))
        .env("OMMD_MEMORY_DIR", tempfile::tempdir().unwrap().path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let combined = format!("{stdout}{stderr}");
    must_contain(&combined, "FAIL");
    must_hits(&s, 0, "分類器無法使用，stub 0 次");
    let _ = s;
}

// ---- 情境 12：auto，一個命令同時對同一主機連線 5 次 ----

#[test]
fn auto_same_host_five_connections_classifier_once() {
    require_bwrap!("auto_same_host_five_connections_classifier_once");
    let s = stub();
    let m = model_stub("allow");

    let cmds: Vec<String> = (0..5).map(|_| curl_stub(s.port)).collect();
    let out = run_with_stub(
        env(
            json!({"enabled": true}),
            json!({"allow": ["Bash"], "defaultMode": "auto"}),
        ),
        m.port,
        &cmds,
    );
    for i in 0..5 {
        must_contain(&text(&out, i), "OK");
    }
    must_hits(&s, 5, "stub 收到 5 次");
    let classifier_reqs = sandbox_network_requests(&m);
    assert_eq!(
        classifier_reqs.len(),
        1,
        "同一主機同一連接埠，分類器請求只有 1 次：{classifier_reqs:?}"
    );
    let _ = m;
}

// ---- 情境 13：auto，主機在允許清單 → 分類器 0 次、stub 1 次；主機在拒絕清單 → 都是 0 次 ----

#[test]
fn auto_listed_host_no_classifier_denied_host_no_stub() {
    require_bwrap!("auto_listed_host_no_classifier_denied_host_no_stub");

    // 允許清單
    let s = stub();
    let m = model_stub("allow");
    let out = run_with_stub(
        env(
            json!({"enabled": true, "network": {"allowedDomains": ["localhost"]}}),
            json!({"allow": ["Bash"], "defaultMode": "auto"}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "OK");
    must_hits(&s, 1, "允許清單，stub 1 次");
    assert_eq!(sandbox_network_requests(&m).len(), 0, "允許清單，分類器 0 次");
    let _ = m;

    // 對照組：拒絕清單
    let s2 = stub();
    let m2 = model_stub("allow");
    let out2 = run_with_stub(
        env(
            json!({"enabled": true, "network": {"deniedDomains": ["localhost"]}}),
            json!({"allow": ["Bash"], "defaultMode": "auto"}),
        ),
        m2.port,
        &[curl_stub(s2.port)],
    );
    let t2 = text(&out2, 0);
    must_contain(&t2, "FAIL");
    must_hits(&s2, 0, "拒絕清單，stub 0 次");
    assert_eq!(sandbox_network_requests(&m2).len(), 0, "拒絕清單，分類器 0 次");
    let _ = m2;
}

// ---- 情境 14：disableBypassPermissionsMode 生效時要求 bypassPermissions ----

#[test]
fn disable_bypass_gate_requires_bypass_permissions() {
    require_bwrap!("disable_bypass_gate_requires_bypass_permissions");
    let s = stub();
    let m = model_stub("allow");

    // 有 disableBypassPermissionsMode，default mode（非 bypassPermissions）→ 拒絕（0 次）
    let out = run_with_stub(
        env(
            json!({"enabled": true}),
            json!({"allow": ["Bash"], "defaultMode": "default"}),
        ),
        m.port,
        &[curl_stub(s.port)],
    );
    let t = text(&out, 0);
    must_contain(&t, "FAIL");
    must_hits(&s, 0, "非 bypassPermissions，0 次");
    let _ = m;

    // 對照組：bypassPermissions → 1 次
    let s2 = stub();
    let m2 = model_stub("allow");
    let out2 = run_with_stub(
        env(
            json!({"enabled": true}),
            json!({"allow": ["Bash"], "defaultMode": "bypassPermissions"}),
        ),
        m2.port,
        &[curl_stub(s2.port)],
    );
    let t2 = text(&out2, 0);
    must_contain(&t2, "OK");
    must_hits(&s2, 1, "bypassPermissions，1 次");
    let _ = m2;
}
