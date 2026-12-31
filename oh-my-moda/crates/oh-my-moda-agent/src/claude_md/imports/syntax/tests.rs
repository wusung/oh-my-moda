//! REQ-312「哪些寫法會匯入」（AC-312-02）。

use super::find;

/// 會匯入 `c1.md`。
#[test]
fn accepted_forms() {
    let forms = [
        "@c1.md", "X @c1.md", "X @c1.md Y", "- @c1.md", "1. @c1.md", "> @c1.md", "> a\n> @c1.md", "# @c1.md", "a\n@c1.md",
        "| a |\n|---|\n| @c1.md |", "|a|\n|---|\n|@c1.md|", "X @c1.md.", "@c1.md,", "@c1.md;", "@c1.md:", "@c1.md!", "@c1.md?",
        "@c1.md)", "@c1.md#sec", "@c1.md#sec.", "**@c1.md**", "*@c1.md*", "<b>@c1.md</b>", "[@c1.md](x)", "text\n      @c1.md",
        "全形空白\u{3000}@c1.md", "`code` @c1.md", "a@b.c @c1.md",
    ];
    for form in forms {
        assert_eq!(find(form).last().map(String::as_str), Some("c1.md"), "{form}");
    }
}

/// 不會匯入 `c1.md`。其中有些會得到不存在的檔名，由載入端忽略。
#[test]
fn rejected_forms() {
    let forms = [
        "foo@c1.md", "中文@c1.md", "\"@c1.md\"", "@\"c1.md\"", "(@c1.md)", "\\@c1.md", "a \\@c1.md", "a\n\\@c1.md", "@@c1.md",
        "@c1.md。", "@c1.md，後", "@c1.md?x", "@c1.md@c2.md", "[x](@c1.md)", "@c1.md** y", "`@c1.md`", "```\n@c1.md\n```",
        "~~~\n@c1.md\n~~~", "    @c1.md", "<!-- @c1.md -->", "a <!-- @c1.md --> b", "---\nx: @c1.md\n---\nbody", "@C1.md",
        "- a\n\n  ```\n  @c1.md\n  ```",
    ];
    for form in forms {
        assert!(!find(form).contains(&"c1.md".to_string()), "{form}：{:?}", find(form));
    }
}

#[test]
fn path_forms() {
    for path in ["./c1.md", "../out/x.md", "~/x.md", "/abs/x.md", "docs/a_b_c.md", "Makefile"] {
        assert_eq!(find(&format!("X @{path} Y")), [path]);
    }
}

#[test]
fn escaped_spaces_are_part_of_the_path() {
    assert_eq!(find(r"@Design\ Docs/d.md"), ["Design Docs/d.md"]);
    assert_eq!(find(r"@./My\ Design\ Docs/d.md x"), ["./My Design Docs/d.md"]);
    assert_eq!(find("@Design Docs/d.md"), ["Design"]);
}

#[test]
fn every_import_is_listed_in_order() {
    assert_eq!(find("@a.md 與 @b.md\n\n- @c.md\n\n`@no.md`\n\n@a.md"), ["a.md", "b.md", "c.md", "a.md"]);
    assert_eq!(find("@~/a.md 與 @~/b.md"), ["~/a.md", "~/b.md"], "`~` 不是刪除線");
    assert!(find("沒有匯入").is_empty());
    assert!(find("@ @. @#x").is_empty());
}

/// 極深的巢狀不會讓程式當掉。
#[test]
fn deep_nesting_does_not_overflow() {
    let nested = format!("{} @c1.md", ">".repeat(5000));
    assert_eq!(find(&nested), ["c1.md"]);
}
