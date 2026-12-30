use super::*;

/// 每個元素是一層設定檔的內容，由高至低。
fn merged(layers: &[&str]) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let files = layers.iter().enumerate().map(|(i, content)| {
        let file = dir.path().join(format!("{i}.json"));
        std::fs::write(&file, content).unwrap();
        (format!("layer{i}"), file)
    });
    merge(files.collect::<Vec<_>>())
}

#[test]
fn layers_are_joined_in_order_without_duplicates() {
    let layers = [r#"{"companyAnnouncements": ["M1", "M2"]}"#, r#"{"companyAnnouncements": ["U1", "M1", "  "]}"#];
    assert_eq!(merged(&layers), ["M1", "M2", "U1"]);
}

#[test]
fn unusable_values_are_skipped() {
    let layers = [r#"{"companyAnnouncements": 7}"#, "not json", "{}", r#"{"companyAnnouncements": ["S", 5, true, "T"]}"#];
    assert_eq!(merged(&layers), ["S", "T"]);
}
