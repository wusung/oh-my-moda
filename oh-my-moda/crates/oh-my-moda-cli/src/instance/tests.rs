use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::*;

/// 安裝一個自備的假 `herdr` 到 PATH 最前端，測試不碰真實 herdr。
/// 假 herdr 依 `--label` 參數回應：
///   swe-123 -> tab create 傳回含 .result.root_pane.pane_id 的 JSON
///   swe-456 -> tab create 傳回 .result.root_pane 但不含 pane_id
///   其他    -> pane run / pane list / pane get 傳回成功，未知呼叫 exit 1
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
    let mut path = dir.to_string_lossy().to_string();
    path.push(':');
    path.push_str(env::var("PATH").unwrap_or_default().as_str());
    // set_var 是 unsafe（process-wide 環境變數），此測試二進位檔內不併行讀取 PATH
    unsafe { env::set_var("PATH", &path) };
}

#[test]
fn start_instance_swe_label_reads_pane_id_from_root_pane() {
    install_fake_herdr();
    let result = start_instance("swe-123");
    assert_eq!(result.get("pane_id").and_then(|v| v.as_str()), Some("wD:pAB"));
    assert_eq!(result.get("status").and_then(|v| v.as_str()), Some("started"));
    assert!(result.get("error").is_none());
}

#[test]
fn start_instance_swe_label_missing_root_pane_pane_id_is_error() {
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
    install_fake_herdr();
    let instances = list_instances();
    assert!(instances.is_array());
}

#[test]
fn pane_id_format_validation_rejects_invalid_pane_id() {
    let result = stop_instance("invalid-pane");
    assert!(result.get("error").is_some());
}
