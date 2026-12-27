//! AC-184-19 的 `127.0.0.1:4000`（內建預設端點）：開發機可能有真的服務在這個埠，
//! 因此以 bubblewrap 建立獨立的網路命名空間，在裡面重新執行本測試檔的 `inside_namespace`。
//! 沒有 bubblewrap，或環境不允許建立命名空間時，印出原因後略過。

use super::moda_key::{assert_blocked, with_moda_key, SOURCES};
use super::support::{count, Sandbox, Stub, A, IGNORED, M};
use serde_json::json;
use std::io::Write;
use std::process::Command;
use std::time::Duration;

const MARK: &str = "D242_IN_NETNS";
const NAMESPACE: [&str; 7] =
    ["--dev-bind", "/", "/", "--unshare-user", "--unshare-net", "--die-with-parent", "--"];

/// 不能使用時回傳原因。
fn unavailable() -> Option<String> {
    match Command::new("bwrap").args(NAMESPACE).arg("true").output() {
        Ok(o) if o.status.success() => None,
        Ok(o) => Some(format!("bwrap 無法建立網路命名空間：{}", String::from_utf8_lossy(&o.stderr).trim())),
        Err(e) => Some(format!("無法執行 bwrap：{e}")),
    }
}

#[test]
fn ac19_built_in_default_endpoint_gets_no_request() {
    if let Some(reason) = unavailable() {
        // 直接寫 stderr：通過的測試不會顯示 `eprintln!` 的內容。
        let _ = writeln!(std::io::stderr(), "略過 AC-184-19 的 127.0.0.1:4000 案例：{reason}");
        return;
    }
    let out = assert_cmd::Command::new("bwrap")
        .args(NAMESPACE)
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "d242_key_endpoint::netns::inside_namespace", "--ignored", "--nocapture"])
        .env(MARK, "1")
        .timeout(Duration::from_secs(300))
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("1 passed"), "{text}");
}

#[test]
#[ignore = "由 ac19_built_in_default_endpoint_gets_no_request 在網路命名空間內執行"]
fn inside_namespace() {
    if std::env::var_os(MARK).is_none() {
        return; // 直接以 --ignored 執行時不碰本機的 4000 埠
    }
    let holder = tempfile::tempdir().unwrap();
    let default = Stub::on("127.0.0.1:4000", holder.path().join("bash.env"));
    for from_claude_env in [false, true] {
        for source in SOURCES {
            let sb = if from_claude_env { Sandbox::new() } else { Sandbox::anthropic_endpoint() };
            if from_claude_env {
                sb.claude_env(json!({"ANTHROPIC_BASE_URL": sb.stub.url()}));
            }
            let sb = with_moda_key(sb, source);
            for args in [&["-p", "hi"][..], &["--list-models"]] {
                assert_blocked(&sb, &sb.run(args), source);
            }
            assert_blocked(&sb, &sb.run_with_stdin(&["setup-token"], M), "ommd setup-token");
            assert_eq!(default.hits(), 0, "{source}：不得改用內建預設端點");
        }
    }

    // FR-184-08：內建預設端點不是 Anthropic 的端點，`ANTHROPIC_API_KEY` 一樣忽略。
    let sb = Sandbox::new().with("ANTHROPIC_API_KEY", A);
    let o = sb.print("hi");
    assert_eq!((o.code, default.hits()), (Some(1), 0), "stderr: {}", o.stderr);
    assert_eq!(count(&o.stderr, IGNORED), 1, "stderr: {}", o.stderr);
    sb.assert_absent(A, &o);

    // 對照組：這個 stub 收得到送往預設端點的請求。
    let sb = Sandbox::new().with("MODA_API_KEY", M);
    let o = sb.print("hi");
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    assert!(!default.keys().is_empty() && default.keys().iter().all(|k| k == M), "{:?}", default.keys());
}
