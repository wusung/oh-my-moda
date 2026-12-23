use super::BashOutputMaxChars;
use crate::settings::Settings;
use serde_json::{json, Value};

fn parse(v: Value) -> Option<usize> {
    serde_json::from_value::<BashOutputMaxChars>(v).ok().map(BashOutputMaxChars::get)
}

#[test]
fn value_is_clamped() {
    for (given, expected) in [(1, 4_000), (3_999, 4_000), (4_000, 4_000), (100_000, 100_000), (128_001, 128_000)] {
        assert_eq!(parse(json!(given)), Some(expected));
    }
}

#[test]
fn only_positive_integers_are_accepted() {
    for bad in [json!(0), json!(-5), json!(1.5), json!("5000"), json!(true), json!([5000])] {
        assert_eq!(parse(bad.clone()), None, "{bad}");
    }
}

#[test]
fn settings_field_reads_the_camel_case_key() {
    let settings: Settings = serde_json::from_value(json!({"model": "m", "bashOutputMaxChars": 50_000})).unwrap_or_default();
    assert_eq!(settings.bash_output_max_chars.map(BashOutputMaxChars::get), Some(50_000));
}
