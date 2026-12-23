use super::*;

fn argv(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn flag_after_double_dash_is_prompt_text() {
    let mut args = argv(&[FLAG, "-p", "--", FLAG]);
    forget(&mut args);
    assert_eq!(args, argv(&["-p", "--", FLAG]));
}

#[test]
fn record_applies_only_to_the_recorded_folder() {
    let mut record = BackgroundSessionRecord::default();
    let folder = Path::new("/w/a");
    assert_eq!(recorded_level(&record, folder), None, "升級前的紀錄沒有欄位");
    for (level, expected) in [
        (TrustLevel::Untrusted, None),
        (TrustLevel::Parent, Some(TrustLevel::Parent)),
        (TrustLevel::Exact, Some(TrustLevel::Exact)),
    ] {
        record.trust = Some(TrustRecord { level, folder: folder.into() });
        assert_eq!(recorded_level(&record, folder), expected);
        assert_eq!(recorded_level(&record, Path::new("/w/b")), None);
    }
}
