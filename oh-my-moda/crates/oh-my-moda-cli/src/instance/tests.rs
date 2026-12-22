// 假 herdr 為 bash 腳本並以 chmod 0755 安裝，僅 unix 編譯（D-040）。
#![cfg(unix)]

use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::*;

/// `env::set_var("OMMD_HERDR_CMD")` 與 `herdr_cmd()` 內的 `env::var("OMMD_HERDR_CMD")`
/// 皆操作行程全域環境變數；cargo 測試預設多執行緒並行，兩者交錯是未定義
/// 行為（Rust std 文件：set_var 不得與其他執行緒的環境變數存取並行）。
/// CI 上會讀到錯誤/空路徑，導致 `Command::new` 失敗並被 `expect` panic。
/// 每個測試在「安裝假 herdr → 呼叫 instance 函式」整段持此鎖，串行化
/// set_var 與 var，避免 CI 偶發性失敗。
static FAKE_HERDR_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 安裝假 herdr 到獨立目錄，並透過 `OMMD_HERDR_CMD` 指定其絕對路徑，
/// 不碰 PATH，避免測試二進位檔內不同 process 因 PATH 競爭而呼叫真 herdr。
fn install_fake_herdr() {
    let dir = env::temp_dir().join(format!(
        "ommd-fake-herdr-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).expect("create fake herdr dir");
    let script = dir.join("herdr");
    fs::write(
        &script,
        "#!/bin/bash\n\
        label=\"\"\n\
        prev=\"\"\n\
        for a in \"$@\"; do\n\
            if [ \"$prev\" = \"--label\" ]; then label=\"$a\"; fi\n\
            prev=\"$a\"\n\
        done\n\
        case \"$label\" in\n\
            swe-123) echo '{\"result\":{\"root_pane\":{\"pane_id\":\"wD:pAB\"}}}'; exit 0 ;;\n\
            swe-456) echo '{\"result\":{\"root_pane\":{}}}'; exit 0 ;;\n\
            *) echo '{}'; exit 0 ;;\n\
        esac\n",
    )
    .expect("write fake herdr script");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod fake herdr");
    unsafe { env::set_var("OMMD_HERDR_CMD", &*script.to_string_lossy()) };
}

#[test]
fn start_instance_swe_label_reads_pane_id_from_root_pane() {
    let _guard = FAKE_HERDR_LOCK.lock().unwrap();
    install_fake_herdr();
    let result = start_instance("swe-123");
    assert_eq!(result.get("pane_id").and_then(|v| v.as_str()), Some("wD:pAB"));
    assert_eq!(result.get("status").and_then(|v| v.as_str()), Some("started"));
    assert!(result.get("error").is_none());
}

#[test]
fn start_instance_swe_label_missing_root_pane_pane_id_is_error() {
    let _guard = FAKE_HERDR_LOCK.lock().unwrap();
    install_fake_herdr();
    let result = start_instance("swe-456");
    assert!(result.get("error").is_some());
    assert!(result.get("pane_id").is_none(), "缺少 root_pane.pane_id 時不應回傳 pane_id 欄位：{result:?}");
    assert!(result
        .get("error")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .contains("Failed to extract pane_id"));
}

#[test]
fn start_instance_invalid_label_returns_error_without_herdr() {
    let _guard = FAKE_HERDR_LOCK.lock().unwrap();
    install_fake_herdr();
    let result = start_instance("invalid-label");
    assert!(result.get("error").is_some());
    assert_eq!(
        result.get("error").and_then(|v| v.as_str()),
        Some("Invalid label: invalid-label. Supported labels: swe-<N>, lead, pm, platform, sa, coordinator, patrol, watchdog")
    );
}

#[test]
fn list_instances_returns_array_with_fake_herdr() {
    let _guard = FAKE_HERDR_LOCK.lock().unwrap();
    install_fake_herdr();
    let instances = list_instances();
    assert!(instances.is_array());
}

#[test]
fn pane_id_format_validation_rejects_invalid_pane_id() {
    let result = stop_instance("invalid-pane");
    assert!(result.get("error").is_some());
}
