use super::{is_unprintable, printable, printable_json};

const EVIL: &str = "a\u{1b}[31m\u{9b}\n\t\r\u{7f}\u{61c}\u{200e}\u{200f}\u{2028}\u{2029}\u{202a}\u{202e}\u{2066}\u{2069}\u{feff}b";

#[test]
fn control_and_direction_characters_are_escaped() {
    let shown = printable(EVIL);
    assert!(!shown.contains(is_unprintable), "{shown:?}");
    assert!(shown.starts_with("a\\u{1b}[31m\\u{9b}\\n\\t\\r\\u{7f}\\u{61c}") && shown.ends_with("\\u{feff}b"), "{shown}");
}

/// 一般文字、引號、反斜線與 emoji 的零寬連接符不變。
#[test]
fn ordinary_text_is_unchanged() {
    for text in ["", "外掛 v1.0", "it's \"x\" \\ y", "👩\u{200d}💻"] {
        assert_eq!(printable(text), text);
    }
}

#[test]
fn json_keeps_the_value() {
    let json = printable_json(&EVIL).unwrap();
    assert!(!json.contains(is_unprintable), "{json:?}");
    assert_eq!(serde_json::from_str::<String>(&json).unwrap(), EVIL);
    assert_eq!(serde_yaml::from_str::<String>(&json).unwrap(), EVIL);
}
