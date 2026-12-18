use oh_my_moda_cli::instance;
use std::env;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process;
use std::time::SystemTime;

/// 測試用假 herdr 放在 PATH 最前端。instance 模組的所有函式皆以
/// `Command::new("herdr")` 呼叫並繼承測試程序環境變數，因此本裝載
/// 不會觸碰真實 herdr 工作區，也不會建立或刪除任何 tab／pane。
const FAKE_HERDR_DIR: &str = "ommd-d004-fake-herdr";

fn fake_herdr_script_content() -> String {
    r#"#!/bin/bash
# 假 herdr，僅供 D-004 測試使用；不操作真實 herdr。
args="$*"
case "$args" in
  *'pane list'*)
    echo '{"result":{"root_pane":[{"pane_id":"wD:pFAKE","tab_label":"wD:t1","agent_name":"fake","status":"idle"}]}}'
    exit 0
    ;;
  *'tab create'*)
    echo '{"result":{"root_pane":{"pane_id":"wD:pAB"}}}'
    exit 0
    ;;
  *'pane get'*)
    echo '{}'
    exit 0
    ;;
  *'pane run'*)
    echo '{}'
    exit 0
    ;;
  *'agent send-keys'*)
    echo '{}'
    exit 0
    ;;
  *'agent read'*)
    printf 'line one\nline two\n'
    exit 0
    ;;
  *)
    echo '{}'
    exit 0
    ;;
esac
"#
    .to_string()
}

/// 假 herdr 目錄：每次呼叫以 process id + 系統時間（納秒）命名，讓 cargo
/// nextest 每個測試（不論同 process 還是跨 process、併行與否）各自擁有
/// 獨立的 `herdr` / `herdr.tmp`，徹底避免互相 rename／覆寫可執行檔導致
/// ETXTBSY 與 NotFound（D-004 跨 process 競態）。
fn fake_herdr_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    env::temp_dir().join(format!("{FAKE_HERDR_DIR}-{}-{}", process::id(), nanos))
}

/// 安裝假 herdr 至 PATH 最前端。每個 process 各自安裝一次到自己的 pid 目錄，
/// 各 process 目錄獨立，不會與其他 process 的假 herdr 競爭。
fn install_fake_herdr() {
    let dir = fake_herdr_dir();
    fs::create_dir_all(&dir).expect("create fake herdr dir");
    let script = dir.join("herdr");
    let tmp = dir.join("herdr.tmp");
    fs::write(&tmp, fake_herdr_script_content()).expect("write fake herdr script");
    fs::set_permissions(&tmp, Permissions::from_mode(0o755)).expect("chmod fake herdr");
    fs::rename(&tmp, &script).expect("rename fake herdr into place");
    let mut path = dir.to_string_lossy().to_string();
    path.push(':');
    path.push_str(env::var("PATH").unwrap_or_default().as_str());
    // set_var 是 process-wide 環境變數；此測試二進位檔內各 process 目錄獨立。
    unsafe { env::set_var("PATH", &path) };
}

#[test]
fn test_list_instances_fake_herdr() {
    install_fake_herdr();
    let instances = instance::list_instances();
    assert!(instances.is_array(), "list_instances 應回傳陣列：{instances:?}");
    let arr = instances.as_array().expect("回傳應為陣列");
    assert_eq!(arr.len(), 1);
    assert_eq!(
        arr[0].get("pane_id").and_then(|v| v.as_str()),
        Some("wD:pFAKE")
    );
    assert_eq!(
        arr[0].get("tab_label").and_then(|v| v.as_str()),
        Some("wD:t1")
    );
    assert!(arr[0].get("error").is_none());
}

#[test]
fn test_start_instance_fixed_label_fake_herdr() {
    install_fake_herdr();
    let result = instance::start_instance("lead");
    assert_eq!(
        result.get("pane_id").and_then(|v| v.as_str()),
        Some("wD:pT")
    );
    assert_eq!(result.get("status").and_then(|v| v.as_str()), Some("started"));
    assert!(result.get("error").is_none());
}

#[test]
fn test_start_instance_swe_label_fake_herdr() {
    install_fake_herdr();
    let result = instance::start_instance("swe-123");
    assert_eq!(
        result.get("pane_id").and_then(|v| v.as_str()),
        Some("wD:pAB")
    );
    assert_eq!(result.get("status").and_then(|v| v.as_str()), Some("started"));
    assert!(result.get("error").is_none());
}

#[test]
fn test_start_instance_invalid_label_no_herdr() {
    install_fake_herdr();
    let result = instance::start_instance("invalid-label");
    assert!(result.get("error").is_some());
    assert!(
        result
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .contains("Invalid label")
    );
}

#[test]
fn test_stop_instance_fake_herdr() {
    install_fake_herdr();
    let result = instance::stop_instance("wD:pFAKE");
    assert_eq!(result.get("status").and_then(|v| v.as_str()), Some("stopped"));
    assert!(result.get("error").is_none());
}

#[test]
fn test_stop_instance_invalid_pane() {
    let result = instance::stop_instance("invalid-pane");
    assert!(result.get("error").is_some());
}

#[test]
fn test_restart_instance_fake_herdr() {
    install_fake_herdr();
    let result = instance::restart_instance("wD:pFAKE");
    assert_eq!(
        result.get("status").and_then(|v| v.as_str()),
        Some("restarted")
    );
    assert!(result.get("error").is_none());
}

#[test]
fn test_logs_instance_fake_herdr() {
    install_fake_herdr();
    let result = instance::logs_instance("wD:pFAKE");
    assert_eq!(
        result
            .get("lines")
            .and_then(|v| v.as_array())
            .map(|a| a.len()),
        Some(2)
    );
    assert!(result.get("error").is_none());
}

#[test]
fn test_logs_instance_invalid_pane() {
    let result = instance::logs_instance("invalid-pane");
    assert!(result.get("error").is_some());
}
