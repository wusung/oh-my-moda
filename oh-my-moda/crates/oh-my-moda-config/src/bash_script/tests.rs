use super::*;

/// 依序列出會執行的簡單命令（含子 shell 與替換），展開顯示為 `$`；`>` 後為寫入目標。
fn commands(items: &[Item], out: &mut Vec<String>) {
    for item in items {
        match item {
            Item::Command(c) => {
                c.subs.iter().for_each(|s| commands(s, out));
                let words = c.words.iter().map(|w| w.text().replace(UNKNOWN, "$"));
                let writes = c.writes.iter().map(|w| format!(">{}", w.text().replace(UNKNOWN, "$")));
                out.push(words.chain(writes).collect::<Vec<_>>().join(" "));
            }
            Item::Group(g) => commands(g, out),
            _ => {}
        }
    }
    out.retain(|c| !c.is_empty());
}

fn run(command: &str) -> Vec<String> {
    let (items, result) = parse(command);
    assert_eq!(result, Ok(()), "{command}");
    let mut out = Vec::new();
    commands(&items, &mut out);
    out
}

#[test]
fn separators_and_groups() {
    assert_eq!(run("a;b&&c||d|e&f\ng |& h"), ["a", "b", "c", "d", "e", "f", "g", "h"]);
    assert_eq!(run("(a; b) && { c; } && ! d"), ["a", "b", "c", "d"]);
    assert_eq!(run("a # b; c\nd#e"), ["a", "d#e"]);
    assert_eq!(run("a \\\n b"), ["a b"]);
}

/// 命令開頭的 `名稱[…]` 整段是一個字詞（以 bash 5.3.9 實測）；其他位置不是。
#[test]
fn an_index_may_contain_blanks_and_operators() {
    assert_eq!(run("a[0 + 1]=1 b c"), ["a[0 + 1]=1 b c"]);
    assert_eq!(run("a[1;2]=1 x=2 b[3 | 4]+=1 c"), ["a[1;2]=1 x=2 b[3 | 4]+=1 c"]);
    assert_eq!(run("if ! a[ 1 ]=1 b; then c; fi"), ["a[ 1 ]=1 b", "c"]);
    assert_eq!(run("a[ # ]; b"), ["a[ # ]", "b"]);
    assert_eq!(run("a[ \"$(b \"]\")\" ]=1 c"), ["b ]", "a[ \"$(b \"]\")\" ]=1 c"]);
    assert_eq!(run("a['$(b)']=1"), ["b", "a['$(b)']=1"]);
    assert_eq!(run("x a[ 1; b ]"), ["x a[ 1", "b ]"]);
    assert_eq!(run("case x in a[bc]) d;; y) a[0 + 1]=1 e;; esac"), ["d", "y", "a[0 + 1]=1 e"]);
    // 樣式與索引分不清楚時不能略過後面的命令
    assert_eq!(parse("case x in y) ;; a[1) b;; c]) ;; esac").1, Err(Broken));
    assert_eq!(assignment("a[b==1]+=c=d"), Some(("a[b==1]+", "c=d")));
    assert_eq!([assignment("a[0]"), assignment("1a=b"), assignment("a-b=c"), assignment("a[0]b=c")], [None; 4]);
}

#[test]
fn compound_commands() {
    assert_eq!(run("if a; then b; elif c; then d; else e; fi"), ["a", "b", "c", "d", "e"]);
    assert_eq!(run("for x in p q; do r $x; done; while s; do t; done"), ["r $", "s", "t"]);
    assert_eq!(run("(case $x in a|b) c;; (d) e;; esac) ; f"), ["b", "c", "d", "e", "f"]);
    assert_eq!(run("f() { a; }; function g { b; }"), ["a", "b"]);
}

#[test]
fn quotes_and_expansions() {
    assert_eq!(run(r#"a 'b;c' "d|e" f\;g "h\$i" '' $j "${k:-}" $1x $"m""#), ["a b;c d|e f;g h$i  $ $ $x m"]);
    assert_eq!(run("a $(b; c \"$(d)\") `e \\`f\\`` <(g) $((1<<(2))) \"$(h)\""), ["b", "d", "c $", "f", "e $", "g", "h", "a $ $ $ $ $"]);
    assert_eq!(run("a $((1<<$(b)))\nc"), ["b", "a $", "c"]);
    assert_eq!(run("a $((b); c)"), ["b", "c", "a $"]);
    assert_eq!(run("a $((b); (c))"), ["b", "c", "a $"]);
    assert_eq!(run("a ${x:-$(b)}"), ["b", "a $"]);
    assert_eq!(run("a $ b$"), ["a $ b$"]);
}

#[test]
fn redirections() {
    assert_eq!(run("a >b 2>>c >|d &>e <>f <g 2>&1 >&- >&h &>>i"), ["a >b >c >d >e >f >h >i"]);
    assert_eq!(run("a 2>b x2>c '2'>d"), ["a x2 2 >b >c >d"]);
    assert_eq!(run("(a) >b; { c; } > d"), ["a", ">b", "c", ">d"]);
}

#[test]
fn heredocs() {
    assert_eq!(run("cat <<E >x\nrm a\n$(b)\nE\nc"), ["cat >x", "b", "c"]);
    assert_eq!(run("cat <<'E'; d\n$(b)\nE\nc"), ["cat", "d", "c"]);
    assert_eq!(run("cat <<-E\n\tz\n\tE\nc <<<w"), ["cat", "c"]);
}

#[test]
fn incomplete_commands_keep_what_was_parsed() {
    for command in ["a; b 'c", "a; b \"c", "a; b $(c", "a; (b", "a; b `c", "a; b ${c", "a; b <<E\nx", "a; b >"] {
        let (items, result) = parse(command);
        let mut out = Vec::new();
        commands(&items, &mut out);
        assert_eq!(result, Err(Broken), "{command}");
        assert_eq!(out[0], "a", "{command}");
    }
    assert_eq!(parse(&"(".repeat(5000)).1, Err(Broken));
    assert_eq!(parse(&"${a:-".repeat(5000)).1, Err(Broken));
    assert_eq!(parse(&"$((".repeat(5000)).1, Err(Broken));
}

#[test]
fn line_break_after_and_continues_the_list() {
    let ops = |c: &str| parse(c).0.into_iter().filter(|i| matches!(i, Item::Op(_))).collect::<Vec<_>>();
    assert_eq!(ops("a &&\n b"), [Item::Op(Op::And)]);
    assert_eq!(ops("a\n b"), [Item::Op(Op::Seq)]);
}
