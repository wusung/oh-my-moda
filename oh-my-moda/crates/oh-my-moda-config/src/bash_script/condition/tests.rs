use crate::bash_script::{parse, parse_as, Broken, Dialect, Heading, Item, Simple};

/// 各個命令的字詞原文；測試式前面加上 `?`。
fn run(command: &str) -> Vec<String> {
    let (items, parsed) = parse(command);
    assert_eq!(parsed, Ok(()), "{command}");
    list(&items)
}

fn list(items: &[Item]) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        match item {
            Item::Command(cmd) => {
                cmd.subs.iter().for_each(|s| out.extend(list(s)));
                out.push(show(cmd));
            }
            Item::Group(inner) => out.extend(list(inner)),
            _ => {}
        }
    }
    out
}

fn show(cmd: &Simple) -> String {
    let words: Vec<&str> = cmd.written.words.iter().map(|w| w.raw.as_str()).collect();
    let mark = if cmd.written.heading == Some(Heading::Condition) { "?" } else { "" };
    let writes = cmd.writes.iter().map(|w| format!(" >{}", w.text())).collect::<String>();
    format!("{mark}{}{writes}", words.join(" "))
}

#[test]
fn operators_are_not_separators() {
    for test in [
        "[[ a && b ]]",
        "[[ a == a || b == c ]]",
        "[[ -f f.txt ]]",
        "[[ abc =~ ^a(b|c) ]]",
        "[[ a =~ x|y ]]",
        "[[ a =~ (x ]] ; y) ]]",
        "[[ a =~ (') ]]; b; [[ ') ]]",
        "[[ a == @(x|a) ]]",
        "[[ a < b ]]",
        "[[ ( a && b ) || c ]]",
        "[[ ! ! a ]]",
        "[[ == == == ]]",
        "[[ -z == ]]",
        "[[ -f -f ]]",
    ] {
        assert_eq!(run(test), [format!("?{test}")], "{test}");
    }
    assert_eq!(run("[[ a>b&&c||d ]]"), ["?[[ a > b && c || d ]]"]);
    assert_eq!(run("[[ (-n a)]]"), ["?[[ ( -n a ) ]]"]);
    assert_eq!(run("[[ a == b\n&&\nc ]]"), ["?[[ a == b && c ]]"]);
}

#[test]
fn commands_around_the_test() {
    assert_eq!(run("[[ a ]]&&b"), ["?[[ a ]]", "b"]);
    assert_eq!(run("if [[ a ]] then b; fi"), ["?[[ a ]]", "b"]);
    for prefix in ["!", "time", "time -p", "time --", "time -p --", "! time -p", "time time", "time !"] {
        assert_eq!(run(&format!("{prefix} [[ a && b ]]; c")), ["?[[ a && b ]]", "c"], "{prefix}");
    }
    // 次序或次數不對時，bash 執行名為 `-p` 的命令
    for prefix in ["time -p -p", "time -- -p"] {
        assert_eq!(run(&format!("{prefix} [[ a && b ]]")).last().unwrap(), "b ]]", "{prefix}");
    }
    assert_eq!(run("for x do [[ a && b ]]; done").last().unwrap(), "?[[ a && b ]]");
    assert_eq!(run("[[ a ]] 2>f"), ["?[[ a ]] >f"]);
    assert_eq!(run("[[ $(b; c) ]]"), ["b", "c", "?[[ $(b; c) ]]"]);
    assert_eq!(run("[[ -v a[$(b)] ]]"), ["b", "?[[ -v a[$(b)] ]]"]);
}

/// 不在命令開頭時 `[[` 是一般字詞。
#[test]
fn only_a_reserved_word_starts_a_test() {
    assert_eq!(run("A=1 [[ a && b ]]"), ["A=1 [[ a", "b ]]"]);
    assert_eq!(run(">f [[ a && b ]]"), ["[[ a >f", "b ]]"]);
    assert_eq!(run("echo [[ a && b ]]"), ["echo [[ a", "b ]]"]);
    assert_eq!(run("'[[' a && b ]]"), ["'[[' a", "b ]]"]);
    assert_eq!(run("case [[ in [[) b;; esac").last().unwrap(), "b");
    let (items, _) = parse_as("[[ a && b ]]", Dialect::Dash.into());
    assert_eq!(list(&items), ["[[ a", "b ]]"]);
}

/// bash 回報語法錯誤的寫法都視為看不懂。
#[test]
fn malformed_tests_are_broken() {
    for command in [
        "[[ a # ]]; b\n]]",
        "[[ a == #x ]]",
        "[[ a\n&& b ]]",
        "[[ a ==\n b ]]",
        "[[ a == ]] ]]",
        "[[ a == (x|a) ]]",
        "[[ a =~ x;b ]]",
        "[[ a =~ [(] ]]",
        "[[ -n a]]",
        "[[ -f ]]",
        "[[ a b ]]",
        "[[ a == b|c ]]",
        "[[ a =~ b&&c d ]]",
        "[[ a ]]x; b",
        "[[ a '-eq' 0 ]]",
        "[[ ]]",
        "[[ ( a ]]",
        "[[ a",
    ] {
        assert_eq!(parse(command).1, Err(Broken), "{command}");
    }
    assert_eq!(parse(&format!("[[ {}", "( ".repeat(5_000))).1, Err(Broken));
}
