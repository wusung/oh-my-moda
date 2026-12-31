use super::*;

#[test]
fn not_unique_lists_match_lines() {
    // `a` 出現在第 1、3、5 行。
    let content = "a\nb\na\nb\na\nb\n";
    let msg = not_unique(content, "a");
    assert!(msg.contains("Found 3 matches of the string to replace, but replace_all is false."));
    assert!(msg.contains("String: a"));
    assert!(msg.contains("Matches start at lines 1, 3, 5."));
    // 訊息不含檔案內容（規則 6）。
    assert!(!msg.contains("b\n"));
}

#[test]
fn not_unique_caps_at_ten() {
    let content = (0..12).map(|_| "x\n").collect::<String>();
    let msg = not_unique(&content, "x");
    assert!(msg.contains("Matches start at lines 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 and 2 more."));
}

#[test]
fn not_found_plain_no_location() {
    let content = "hello world\n";
    let msg = not_found(content, "nope-xyz");
    assert_eq!(
        msg,
        "String to replace not found in file.\nString: nope-xyz"
    );
    assert!(!msg.contains("closest"));
    assert!(!msg.contains("literal \\n"));
}

#[test]
fn file_content_is_not_in_the_message() {
    // 檔案真的含獨有字串，走「附加位置」那條路，但訊息不得含檔案內容（規則 6）。
    let content = "a\nSECRET-IN-FILE\nc\n";
    let msg = not_found(content, "a\nb\nc");
    assert!(msg.contains("lines 1-3; line 2 of old_string does not match"), "{msg}");
    assert!(!msg.contains("SECRET-IN-FILE"), "{msg}");
    let msg = not_unique("x SECRET-IN-FILE\nx\n", "x");
    assert!(msg.contains("lines 1, 2.") && !msg.contains("SECRET-IN-FILE"), "{msg}");
}

#[test]
fn not_found_closest_one_line_different() {
    let content = "line1\nline2-CHANGED\nline3\n";
    let old = "line1\nline2\nline3";
    let msg = not_found(content, old);
    assert!(msg.contains(
        "The closest text is at lines 1-3; line 2 of old_string does not match. Read those lines again before retrying."
    ));
}

#[test]
/// old_string 開頭有空白行：行號以 old_string 原本行計，相符起點是舊檔案的第 1 行。
fn not_found_old_starts_with_blank_line() {
    let content = "a\nX\nc\n";
    let old = "\na\nb\nc";
    let msg = not_found(content, old);
    assert!(msg.contains("lines 1-3; line 3 of old_string does not match"), "{msg}");
}

#[test]
fn not_found_closest_only_indent_different_matches() {
    // 忽略行首尾空白：縮排不同仍視為相符，無不符行。
    let content = "  foo\nbar\n";
    let old = "foo\nbar";
    let msg = not_found(content, old);
    assert!(msg.contains("The closest text is at lines 1-2."));
    assert!(!msg.contains("does not match"));
}

#[test]
fn not_found_less_than_half_not_attached() {
    // 與檔案只有一行非空白行相符（少於一半），不附加位置。
    let content = "match-here\nunrelated\nunrelated\nunrelated\n";
    let old = "match-here\nother\nother\nother\n";
    let msg = not_found(content, old);
    assert!(!msg.contains("closest"));
    assert_eq!(
        msg,
        "String to replace not found in file.\nString: match-here\nother\nother\nother\n"
    );
}

#[test]
fn not_found_more_than_half_attached() {
    // 只差一個條件：多一行相符，超過一半，附加位置。
    let content = "match-here\nother\nunrelated\nunrelated\n";
    let old = "match-here\nother\nother\nother\n";
    let msg = not_found(content, old);
    assert!(msg.contains("The closest text is at lines 1-4; lines 3, 4 of old_string do not match."));
}

#[test]
fn not_found_literal_n_suggests_real_line_breaks() {
    let content = "a\nb\n";
    let msg = not_found(content, "a\\nb");
    assert!(msg.contains("old_string contains a literal \\n; use real line breaks."));
}

#[test]
fn not_found_file_over_limit_not_attached() {
    let content = (0..20001).map(|_| "x\n").collect::<String>();
    let old = "y";
    let msg = not_found(&content, old);
    assert!(!msg.contains("closest"));
    assert_eq!(msg, "String to replace not found in file.\nString: y");
}

#[test]
fn not_found_within_limit_attached() {
    let content = "a\nb\na\n";
    let old = "a\nb\nc\n"; // 行 1-2 相符（2/3 ≥ 一半），行 3 不符
    let msg = not_found(content, old);
    assert!(msg.contains("The closest text is at lines 1-3; line 3 of old_string does not match."));
}

#[test]
fn not_found_old_over_limit_not_attached() {
    let content = "a\nb\n";
    let old = (0..201).map(|_| "x\n").collect::<String>();
    let msg = not_found(content, &old);
    assert!(!msg.contains("closest"));
}
