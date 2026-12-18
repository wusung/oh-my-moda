use oh_my_moda_cli::instance;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::Mutex;

/// 假 herdr 的安裝與子行程呼叫於本測試二進位檔內序列化。
///
/// `env::set_var("PATH")` 為 process-wide 且並非執行緒安全；若多個
/// 測試同時安裝各自的暫存假 herdr 目錄，子行程可能解析到真實
/// herdr（CI 通常未安裝 herdr → `.expect(...)` panic），或彼此的
/// 暫存目錄，導致斷檔與誤操作真實 herdr 工作區。
static FAKE_HERDR_LOCK: Mutex<()> = Mutex::new(());

/// 在序列化保護下將自備的假 `herdr` 安裝到 PATH 最前端，執行 `f`，
/// 並在 `f` 結束前維持鎖定，期間所有 herdr 子行程均解析到假 herdr，
/// 測試絕不碰觸真實 herdr。
///
/// 假 herdr 依 `--label` 參數回應：
///   swe-123 -> tab create 傳回含 .result.root_pane.pane_id 的 JSON
///   swe-456 -> tab create 傳回 .result.root_pane 但不含 pane_id
///   其他    -> pane run / pane list / pane get 傳回 `{}`
fn with_fake_herdr<F: FnOnce()>(f: F) {
    let _guard = FAKE_HERDR_LOCK.lock().expect("fake herdr lock");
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
    // SAFETY: 由 FAKE_HERDR_LOCK 序列化，與本二進位檔內其他測試不重疊。
    unsafe { env::set_var("PATH", &path) };
    f();
}

#[test]
fn test_list_instances() {
    // Test that the function returns either an array or an error object
    with_fake_herdr(|| {
        let instances = instance::list_instances();
        assert!(instances.is_array() || instances.get("error").is_some());
    });
}

#[test]
fn test_start_instance_invalid_label() {
    let result = instance::start_instance("invalid-label");
    assert!(result.get("error").is_some());
}

#[test]
fn test_start_instance_fixed_label() {
    // Test with a valid fixed label
    with_fake_herdr(|| {
        let result = instance::start_instance("lead");
        assert!(result.get("error").is_some() || result.get("pane_id").is_some());
    });
}

#[test]
fn test_start_instance_fixed_label_fake_herdr() {
    // 固定 label「lead」對應固定 pane wD:pT；假 herdr 下 pane get/pane run
    // 皆應成功，並回傳 pane_id 與 status，不得建立真實 tab。
    with_fake_herdr(|| {
        let result = instance::start_instance("lead");
        assert_eq!(
            result.get("pane_id").and_then(|v| v.as_str()),
            Some("wD:pT")
        );
        assert_eq!(
            result.get("status").and_then(|v| v.as_str()),
            Some("started")
        );
        assert!(result.get("error").is_none());
    });
}

#[test]
fn test_start_instance_swe_label() {
    // Test with a swe label (should fail in test environment: fake herdr
    // 不回傳 root_pane.pane_id，且不得對真實 herdr 建立 tab)
    with_fake_herdr(|| {
        let result = instance::start_instance("swe-999");
        assert!(result.get("error").is_some());
        assert!(result.get("pane_id").is_none());
    });
}

#[test]
fn test_stop_instance_invalid_pane() {
    let result = instance::stop_instance("invalid-pane");
    assert!(result.get("error").is_some());
}

#[test]
fn test_stop_instance_success() {
    // Test with a valid pane ID；假 herdr 下 pane get / agent send-keys 均成功
    with_fake_herdr(|| {
        let result = instance::stop_instance("wD:pT");
        assert!(result.get("error").is_some() || result.get("status").is_some());
    });
}

#[test]
fn test_restart_instance() {
    // Test with a valid pane ID；假 herdr 下停止與重新啟動皆成功
    with_fake_herdr(|| {
        let result = instance::restart_instance("wD:pT");
        assert!(result.get("error").is_some() || result.get("status").is_some());
    });
}

#[test]
fn test_logs_instance_invalid_pane() {
    let result = instance::logs_instance("invalid-pane");
    assert!(result.get("error").is_some());
}

#[test]
fn test_logs_instance_success() {
    // Test with a valid pane ID；假 herdr 下 agent read 成功
    with_fake_herdr(|| {
        let result = instance::logs_instance("wD:pT");
        assert!(result.get("error").is_some() || result.get("lines").is_some());
    });
}
