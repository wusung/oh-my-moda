use super::{heredoc_bodies, layers, scan};
use crate::bash_script::Item;

/// 找到的命令，依文字排序。
fn found(text: &str) -> Vec<String> {
    fn walk(items: &[Item], out: &mut Vec<String>) {
        for item in items {
            match item {
                Item::Command(cmd) => {
                    cmd.subs.iter().for_each(|sub| walk(sub, out));
                    out.push(cmd.words.iter().map(|w| w.text()).collect::<Vec<_>>().join(" "));
                }
                Item::Group(inner) => walk(inner, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    scan(text, &mut 100_000).subs.iter().for_each(|sub| walk(sub, &mut out));
    out.sort();
    out.dedup();
    out
}

#[test]
fn substitutions_are_found_anywhere() {
    for text in [
        "'$(t x)'", "\"\\$(t x)\"", "# $(t x)", "'${ t x; }'", "'${| t x; }'", "'<(t x)'", "'>(t x)'", "'`t x`'", "\\`t x\\`", "\\\\\\`t x\\\\\\`",
        "$(cat <<'E'\n`t x`\nE\n)", "`cat <<'E'\n\\`t x\\`\nE\n`", "it's `t x`", "` `t x`", "\\$\\\n(t x)",
    ] {
        assert!(found(text).contains(&"t x".to_string()), "{text:?} {:?}", found(text));
    }
    assert!(found("a $b ${c} (d) < e `").is_empty());
}

#[test]
fn unreadable_fragments_are_reported() {
    assert_eq!(scan("a $(b 'c", &mut 100).broken, ["$(b 'c"]);
    assert_eq!(scan("`b 'c` d", &mut 100).broken, ["b 'c`"]);
    assert!(scan("a `b", &mut 100).broken.is_empty());
}

#[test]
fn work_is_limited() {
    let mut work = 1_000;
    assert!(scan(&"$(a ".repeat(2_000), &mut work).gave_up);
    assert_eq!(work, 0);
    // 反斜線每層減半，層數不會太多
    assert!(layers(&"\\".repeat(10_000)).len() < 20);
}

#[test]
fn bodies_end_at_the_delimiter() {
    let bodies = |text: &str| heredoc_bodies(text, &mut 1_000);
    assert_eq!(bodies("cat <<'E' | b; c\nx\ny\nE\nz"), ["x\ny"]);
    assert_eq!(bodies("cat <<-  \"E\"\n\tx\n\tE\nz"), ["\tx"]);
    assert_eq!(bodies("cat <<A <<B\n1\nA\n2\nB"), ["1", "1\nA\n2"]);
    assert_eq!(bodies("cat <<E\nx"), ["x"]);
    assert!(bodies("cat <<< x\ny").is_empty());
}
