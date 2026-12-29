use super::*;

fn expanded(patterns: &[&str]) -> Vec<String> {
    let patterns: Vec<String> = patterns.iter().map(|p| p.to_string()).collect();
    expand(&patterns).unwrap_or_default()
}

#[test]
fn braces_expand_and_multiply() {
    assert_eq!(expanded(&["src/*.{ts,tsx}"]), ["src/*.ts", "src/*.tsx"]);
    assert_eq!(expanded(&["n/{a,b{1,2}}.ts"]), ["n/a.ts", "n/b1.ts", "n/b2.ts"]);
    assert_eq!(expanded(&["{a,b}/{c,d}/*.{ts,tsx}"]).len(), 8);
    assert_eq!(expanded(&["a/{x}.ts"]), ["a/x.ts"]);
}

#[test]
fn unmatched_braces_are_text() {
    for pattern in ["q/{a.ts", "q/a}.ts", "i/{}.ts"] {
        assert_eq!(expanded(&[pattern]), [pattern]);
    }
}

/// 沒有樣式，或全部都是 `**`：啟動時載入。
#[test]
fn everything_means_launch() {
    for patterns in [&[][..], &["**"], &["/**"], &["**/**"]] {
        assert_eq!(expanded(patterns), Vec::<String>::new(), "{patterns:?}");
    }
    assert_eq!(expanded(&["**", "src/**"]), ["**", "src"]);
    assert_eq!(expanded(&["**/*"]), ["**/*"]);
}

/// 超過預算的樣式原樣保留；其他樣式不受影響，沒有大括號的不計入。
#[test]
fn budget_is_shared_by_one_file() {
    let choices = |n: usize| format!("{{{}}}", (0..n).map(|i| i.to_string()).collect::<Vec<_>>().join(","));
    let (fits, too_many) = (choices(MAX_PATTERNS), choices(MAX_PATTERNS + 1));
    assert_eq!(expanded(&[&fits]).len(), MAX_PATTERNS);
    assert_eq!(expanded(&[&too_many, "{a,b}", "c"]), [too_many.as_str(), "a", "b", "c"]);
    assert_eq!(expanded(&[&fits, "{a,b}", "c"]).split_off(MAX_PATTERNS), ["{a,b}", "c"]);
    let huge = "{a,b}".repeat(64);
    assert_eq!(expanded(&[&huge, "c"]), [huge.as_str(), "c"]);
    let long = format!("{{a,b}}{}", "x".repeat(MAX_BYTES));
    assert_eq!(expanded(&[&long, "c"]), [long.as_str(), "c"]);
}
