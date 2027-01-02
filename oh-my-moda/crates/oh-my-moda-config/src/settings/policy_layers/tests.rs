//! D-168：managed 層存在但未設 `enforceAvailableModels` 時，視為 false，忽略 file 層（AC-175-16）。
use super::super::tests::load_policy_isolated;

fn ignore_warnings(warnings: &[String]) -> usize {
    warnings
        .iter()
        .filter(|w| w.contains("enforceAvailableModels") && w.contains("已忽略"))
        .count()
}

#[test]
fn d168_managed_with_other_keys_ignores_file() {
    // managed 有其他鍵、未設 enforce → 視為 false，**不讀 file 層**；恰一條忽略警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": true, "availableModels": ["haiku"]}"#),
        Some(r#"{"cleanupPeriodDays": 30}"#),
    );
    assert!(!report.settings.model_policy.enforce);
    assert_eq!(
        ignore_warnings(&report.warnings),
        1,
        "warnings: {:?}",
        report.warnings
    );
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("managed settings 存在但未設 enforceAvailableModels，視為 false；已忽略")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn d168_managed_empty_object_reads_file() {
    // managed 為 {} → 不存在，讀 file；無忽略警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": true}"#),
        Some(r#"{}"#),
    );
    assert!(report.settings.model_policy.enforce);
    assert_eq!(
        ignore_warnings(&report.warnings),
        0,
        "warnings: {:?}",
        report.warnings
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn d168_managed_absent_reads_file() {
    // managed 不存在 → 讀 file；無忽略警告
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": true}"#),
        None,
    );
    assert!(report.settings.model_policy.enforce);
    assert_eq!(
        ignore_warnings(&report.warnings),
        0,
        "warnings: {:?}",
        report.warnings
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn d168_managed_sets_enforce_wins_over_file() {
    // managed 有設 enforce → managed 勝出；file 也有設時恰一條沿用舊文字
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": false}"#),
        Some(r#"{"enforceAvailableModels": true}"#),
    );
    assert!(report.settings.model_policy.enforce);
    assert_eq!(
        ignore_warnings(&report.warnings),
        1,
        "warnings: {:?}",
        report.warnings
    );
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("enforceAvailableModels 已由 managed settings 設定，已忽略")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn d168_managed_enforce_only_file_list_oq9() {
    // managed 只設 enforce、清單在 file 層（OQ-9）→ managed 的 enforce 勝出；file 清單生效、忽略警告 0 條
    let (report, base) = load_policy_isolated(
        Some(r#"{"availableModels": ["haiku"]}"#),
        Some(r#"{"enforceAvailableModels": true}"#),
    );
    assert!(report.settings.model_policy.enforce);
    assert_eq!(
        report.settings.model_policy.available.as_deref(),
        Some(&["haiku".to_string()][..])
    );
    assert_eq!(
        ignore_warnings(&report.warnings),
        0,
        "warnings: {:?}",
        report.warnings
    );
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("已改解析為 'haiku'")),
        "warnings: {:?}",
        report.warnings
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn d168_managed_invalid_enforce_is_not_reported_as_unset() {
    // managed 型別錯誤、file 有 enforce → enforce=false；一條「已由 managed settings 設定，已忽略」、一條「型別錯誤」，沒有「存在但未設」
    let (report, base) = load_policy_isolated(
        Some(r#"{"enforceAvailableModels": true}"#),
        Some(r#"{"enforceAvailableModels": "yes"}"#),
    );
    assert!(!report.settings.model_policy.enforce);
    let hits: Vec<_> = report
        .warnings
        .iter()
        .filter(|w| w.contains("enforceAvailableModels 已由 managed settings 設定，已忽略"))
        .collect();
    assert_eq!(hits.len(), 1, "warnings: {:?}", report.warnings);
    assert!(report
        .warnings
        .iter()
        .any(|w| w.contains("enforceAvailableModels 型別錯誤（應為 boolean），視同未設")));
    assert!(!report
        .warnings
        .iter()
        .any(|w| w.contains("存在但未設 enforceAvailableModels")));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn d414_managed_empty_list_leaves_only_the_admin_default() {
    for list in [r#"[]"#, r#"["default"]"#] {
        for default in [r#""model": {"name": "m-default"}"#, r#""env": {"OMMD_MODEL": "m-default"}"#] {
            let managed = format!(r#"{{"availableModels": {list}, {default}}}"#);
            let (report, base) = load_policy_isolated(None, Some(&managed));
            assert_eq!(report.settings.model_policy.available.as_deref(), Some(&[][..]), "{managed}");
            assert!(report.settings.model_allowed("m-default"), "{managed}");
            assert!(!report.settings.model_allowed("m-other"), "{managed}");
            let _ = std::fs::remove_dir_all(&base);
        }
    }
}

#[test]
fn d414_file_layer_empty_list_is_still_unset() {
    let (report, base) = load_policy_isolated(Some(r#"{"availableModels": []}"#), None);
    assert!(report.settings.model_policy.available.is_none());
    let _ = std::fs::remove_dir_all(&base);
}
