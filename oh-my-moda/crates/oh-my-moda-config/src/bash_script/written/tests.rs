use super::super::{parse, parse_as, Dialect, Item};
use super::*;

fn commands(items: &[Item]) -> Vec<&Simple> {
    items.iter().filter_map(|i| if let Item::Command(cmd) = i { Some(cmd) } else { None }).collect()
}

fn raws(words: &[Token]) -> Vec<&str> {
    words.iter().map(|w| w.raw.as_str()).collect()
}

#[test]
fn words_keep_quotes_and_expansions() {
    let (items, parsed) = parse(r#"a 'b c' \d "$HOME/$(x "y")" $((1+2))"#);
    assert_eq!(parsed, Ok(()));
    let words = &commands(&items)[0].written.words;
    assert_eq!(raws(words), ["a", "'b c'", "\\d", r#""$HOME/$(x "y")""#, "$((1+2))"]);
    let plain: Vec<&str> = words.iter().map(|w| w.plain.as_str()).collect();
    assert_eq!(plain, ["a", "b c", "d", r#"$HOME/$(x "y")"#, "$((1+2))"]);
    assert_eq!(words[3].expansions, ["$HOME", r#"$(x "y")"#]);
    assert_eq!(words[4].expansions, ["$((1+2))"]);
}

#[test]
fn redirects_keep_their_place() {
    let (items, _) = parse("! a 2>&1 b &> 'f' c");
    let written = &commands(&items)[0].written;
    assert_eq!(raws(&written.words), ["a", "b", "c"]);
    let redirects: Vec<_> = written.redirects.iter().map(|r| (r.at, r.op, r.fd.as_str(), r.raw.as_str(), r.target.plain.as_str())).collect();
    assert_eq!(redirects, [(1, ">&", "2", "2>&1", "1"), (2, "&>", "", "&> 'f'", "f")]);
}

#[test]
fn headings_are_not_commands() {
    let heading = |text: &str| commands(&parse(text).0)[0].written.heading.clone();
    assert!(matches!(heading("for i in a b; do x; done"), Some(Heading::For(w)) if raws(&w) == ["i", "in", "a", "b"]));
    assert!(matches!(heading("select i in a; do x; done"), Some(Heading::Select(_))));
    assert!(matches!(heading("case a in a) x;; esac"), Some(Heading::Case(_))));
    // 省略 `in` 時，命令接在 `do` 後面
    let (items, _) = parse("for i do x a; done");
    let found = commands(&items);
    assert!(matches!(&found[0].written.heading, Some(Heading::For(w)) if raws(w) == ["i"]));
    assert_eq!(raws(&found[1].written.words), ["x", "a"]);
    // 只有會展開的 heredoc 另列一項
    let docs = |text: &str| commands(&parse(text).0).iter().filter(|c| c.written.heading == Some(Heading::Heredoc)).count();
    assert_eq!((docs("a <<E\nb\nE\n"), docs("a <<'E'\nb\nE\n")), (1, 0));
}

#[test]
fn dash_does_not_know_dollar_quotes() {
    let text = "a $'\\'; b #'";
    assert_eq!(commands(&parse(text).0).len(), 1);
    let (items, parsed) = parse_as(text, Dialect::Dash.into());
    assert_eq!((commands(&items).len(), parsed), (2, Ok(())));
}
