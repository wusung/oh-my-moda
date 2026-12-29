use super::*;

fn paths(yaml: &str) -> Vec<String> {
    let text = format!("---\n{yaml}\n---\nBODY\n");
    let parsed = parse(&text);
    assert_eq!(parsed.body, "BODY\n", "{yaml}");
    parsed.paths
}

#[test]
fn strings_and_lists_split_on_commas_outside_braces() {
    let two = ["src/**/*.{ts,tsx}", "lib/*.ts"];
    assert_eq!(paths(r#"paths: "src/**/*.{ts,tsx}, lib/*.ts""#), two);
    assert_eq!(paths("paths:\n  - \"src/**/*.{ts,tsx}\"\n  - 'lib/*.ts'"), two);
    assert_eq!(paths(r#"paths: ["src/**/*.{ts,tsx},lib/*.ts"]"#), two);
}

/// 沒有可用的 `paths` 時是啟動載入的規則；frontmatter 一律移除。
#[test]
fn missing_or_unusable_paths() {
    for yaml in ["description: x", "paths:", "paths: []", "paths: \"\"", "paths: 5", "paths:\n  a: b", "- a"] {
        assert_eq!(paths(yaml), Vec::<String>::new(), "{yaml}");
    }
}

/// Claude Code 2.1.358 實測：單行的值沒加引號仍可用，清單項目不行。
#[test]
fn unquoted_globs_are_accepted_on_one_line() {
    assert_eq!(paths("paths: **/*.ts"), ["**/*.ts"]);
    assert_eq!(paths("foo: [x\npaths: \"b/*.ts\""), ["b/*.ts"]);
    assert_eq!(paths("paths: [unclosed"), ["[unclosed"]);
    let text = "---\npaths:\n  - **/*.ts\n---\nBODY";
    let parsed = parse(text);
    assert_eq!((parsed.paths.len(), parsed.body, parsed.error.is_some()), (0, "BODY", true));
}

#[test]
fn text_without_frontmatter_is_unchanged() {
    for text in ["BODY\n", "---\npaths: \"a\"\nBODY", "", "\u{feff}BODY", " ---\nx\n---\n"] {
        assert_eq!(parse(text), Parsed { body: text, ..Parsed::default() });
    }
    let parsed = parse("\u{feff}---\r\npaths: \"a/*\"\r\n---\r\nBODY\r\n");
    assert_eq!((parsed.paths.as_slice(), parsed.body), (&["a/*".to_string()][..], "BODY\r\n"));
}
