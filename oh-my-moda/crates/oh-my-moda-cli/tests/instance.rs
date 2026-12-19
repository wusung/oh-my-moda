use oh_my_moda_cli::instance;
use std::env;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::sync::{Once, OnceLock};
use tempfile::TempDir;

/// 測試用假 herdr 放在 PATH 最前端。instance 模組的所有函式皆以
/// `Command::new("herdr")` 呼叫並繼承測試程序環境變數，因此本裝載
/// 不會觸碰真實 herdr 工作區，也不會建立或刪除任何 tab／pane。
const FAKE_HERDR_DIR: &str = "ommd-d004-fake-herdr";

static FAKE_HERDR: OnceLock<TempDir> = OnceLock::new();
static PATH_SET: Once = Once::new();

struct FakeHerdr;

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

/// 安裝假 herdr 至 PATH 最前端。假 herdr 目錄在整個測試二進位檔
/// 期間共用（`OnceLock`），避免併行測試互相覆寫 PATH 並刪除對方
/// 正在使用的可執行檔。目錄於進程結束時由 `TempDir::Drop`
/// `remove_dir_all` 清掉，不留在 /tmp。
fn install_fake_herdr() -> FakeHerdr {
    let dir = FAKE_HERDR.get_or_init(|| {
        let dir = tempfile::Builder::new()
            .prefix(&format!("{FAKE_HERDR_DIR}-"))
            .tempdir()
            .expect("create fake herdr dir");
        let script = dir.path().join("herdr");
        let tmp = dir.path().join("herdr.tmp");
        fs::write(&tmp, fake_herdr_script_content()).expect("write fake herdr script");
        fs::set_permissions(&tmp, Permissions::from_mode(0o755)).expect("chmod fake herdr");
        fs::rename(&tmp, &script).expect("rename fake herdr into place");
        dir
    });

    PATH_SET.call_once(|| {
        let mut path = dir.path().to_string_lossy().to_string();
        path.push(':');
        path.push_str(env::var("PATH").unwrap_or_default().as_str());
        // set_var 是 process-wide 環境變數；只設一次，後續測試共用同一個
        // 假 herdr 目錄。
        unsafe { env::set_var("PATH", &path) };
    });

    FakeHerdr
}

#[test]
fn test_list_instances_fake_herdr() {
    let _fake = install_fake_herdr();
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
    let _fake = install_fake_herdr();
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
    let _fake = install_fake_herdr();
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
    let _fake = install_fake_herdr();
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
    let _fake = install_fake_herdr();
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
    let _fake = install_fake_herdr();
    let result = instance::restart_instance("wD:pFAKE");
    assert_eq!(
        result.get("status").and_then(|v| v.as_str()),
        Some("restarted")
    );
    assert!(result.get("error").is_none());
}

#[test]
fn test_logs_instance_fake_herdr() {
    let _fake = install_fake_herdr();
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
