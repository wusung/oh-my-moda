use super::enabled;

#[test]
fn only_true_values_enable_safe_mode() {
    for value in ["1", "true", "TRUE", "yes", "on"] {
        assert!(enabled(Some(value)), "{value}");
    }
    for value in [None, Some(""), Some("0"), Some("false"), Some("off"), Some("2")] {
        assert!(!enabled(value), "{value:?}");
    }
}
