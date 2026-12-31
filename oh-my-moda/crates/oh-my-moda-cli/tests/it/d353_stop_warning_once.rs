//! D-353：Stop hook 失敗的警告裡，hook 的 stderr 只出現一次。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use serde_json::json;
use std::process::Stdio;

#[test]
fn d353_stop_hook_stderr_is_printed_once() {
    let sb = Sandbox::new();
    sb.settings(json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "printf 'D353-%s\\n' MARK >&2; exit 1"}]}]}}));
    let (stub, port) = Stub::start(vec![]);
    let out = sb.command(port, &["-p", "go"]).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    assert_eq!(stub.received(), 1);
    assert!(stderr.contains("Stop hook failed"), "{stderr}");
    assert_eq!(stderr.matches("D353-MARK").count(), 1, "{stderr}");
}
