use super::*;

#[test]
fn poll_reports_initial_change_and_removal() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("keybindings.json");
    let mut w = KeybindingsWatcher::new(&path);
    assert_eq!(w.path(), path.as_path());

    // 首次 poll：檔案不存在 → 預設、無警告。
    let (eff, report) = w.poll().expect("first poll loads");
    assert!(report.warnings.is_empty());
    assert!(eff.get("Chat", "ctrl+s").is_some());
    assert!(w.poll().is_none(), "unchanged → no reload");

    // 新建檔案 → 熱載入，不需重啟 (FR-078-06)。
    fs::write(&path, r#"{"bindings":[{"context":"Chat","bindings":{"ctrl+s":null}}]}"#).unwrap();
    let (eff, _) = w.poll().expect("created → reload");
    assert!(eff.get("Chat", "ctrl+s").is_none());
    assert!(w.poll().is_none());

    // 修改內容（長度不同）→ 再次載入。
    fs::write(
        &path,
        r#"{"bindings":[{"context":"Chat","bindings":{"ctrl+e":"chat:externalEditor"}}]}"#,
    )
    .unwrap();
    let (eff, _) = w.poll().expect("modified → reload");
    assert_eq!(
        eff.get("Chat", "ctrl+e").map(|a| a.to_string()).as_deref(),
        Some("chat:externalEditor")
    );
    assert!(eff.get("Chat", "ctrl+s").is_some(), "previous unbind no longer applies");

    // 刪除 → 回到預設。
    fs::remove_file(&path).unwrap();
    let (eff, report) = w.poll().expect("removed → reload");
    assert!(report.warnings.is_empty());
    assert!(eff.get("Chat", "ctrl+e").is_none());
}

#[test]
fn broken_file_keeps_defaults_and_warns() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("keybindings.json");
    fs::write(&path, "[1,").unwrap();
    let (eff, report) = load_effective(&path);
    assert!(report.has_errors);
    assert!(report.warnings.iter().any(|w| w.contains("using defaults")));
    assert_eq!(eff.len(), EffectiveBindings::defaults().len());
}
