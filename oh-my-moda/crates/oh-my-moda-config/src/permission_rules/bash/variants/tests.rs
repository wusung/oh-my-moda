use std::rc::Rc;

use super::pieces::{may_vanish, pieces, Piece};
use super::*;
use crate::bash_script::{parse, Item};

fn first(command: &str) -> (Vec<Item>, Simple) {
    let (items, parsed) = parse(command);
    assert!(parsed.is_ok(), "{command}");
    let last = items.iter().rev().find_map(|i| if let Item::Command(cmd) = i { Some(cmd.clone()) } else { None });
    (items, last.unwrap())
}

/// 最後一個命令的其他寫法。
fn listed(command: &str) -> Vec<String> {
    let (items, cmd) = first(command);
    let found = variants(&cmd, &Definitions::collect(&items, &Rc::default()), Scripts::Written);
    assert!(!found.gave_up, "{command}");
    let text = |list: &Vec<Word>| list.iter().map(|w| w.1.raw.as_str()).collect::<Vec<_>>().join(" ");
    let mut out: Vec<_> = found.lists.iter().map(text).collect();
    out.sort();
    out.dedup();
    out
}

#[test]
fn quoted_parts_are_kept_apart() {
    let token = &first("a\"$x b\"'c'$y").1.written.words[0];
    let text = |text: &str, quoted| Piece::Text { text: text.into(), quoted };
    let expansion = |text: &str, quoted| Piece::Expansion { text: text.into(), quoted };
    assert_eq!(pieces(token), [text("a", false), expansion("$x", true), text(" bc", true), expansion("$y", false)]);
}

#[test]
fn only_words_without_text_may_vanish() {
    let vanishes = |word: &str| may_vanish(&first(&format!("{word} a")).1.written.words[0]);
    for word in ["$x", "$x$y", "\"$@\"", "\"$@$x\"", "{,}", "{,{,}}", "$(a)"] {
        assert!(vanishes(word), "{word}");
    }
    for word in ["\"$x\"", "$x\"\"", "a", "{}", "{a,}", "$x/", "'$x'", "\\$x", "$?", "$((1))", "\"$@\"''", "''"] {
        assert!(!vanishes(word), "{word}");
    }
}

#[test]
fn variants_replace_only_the_command_and_its_prefixes() {
    assert_eq!(listed("echo $x"), Vec::<String>::new());
    assert_eq!(listed("$x a $x"), ["a $x"]);
    assert_eq!(listed("x=a; $x b $x"), ["a b $x", "b $x"]);
    assert_eq!(listed("x='a b'; \"$x\" c"), ["a\\ b c"]);
    assert_eq!(listed("x=a; x=b; ${x}c d"), ["ac d", "bc d", "c d"]);
    assert_eq!(listed("a$x b"), ["a b"]);
    // `y` 執行時可能還沒有設定
    assert_eq!(listed("y=b; x=a; $x$y c"), ["a c", "ab c", "b c", "c"]);
    assert_eq!(listed("{a,b}$x c"), ["a b c", "a b$x c"]);
    assert_eq!(listed("x=a; {,}$x b"), ["a a b", "b"]);
    assert_eq!(listed("x=a; \"$@\"$x b"), ["a b", "b"]);
    assert_eq!(listed("hash -p /b/a c; c d"), ["/b/a d"]);
}
