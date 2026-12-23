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

/// 命令開頭的條件（修正輪 3，以 bash 5.3.9 逐一實測）：保留字只在有效的位置才延續命令開頭。
#[test]
fn only_a_leading_name_starts_an_index() {
    let has_t = |command: &str| {
        let mut out = Vec::new();
        commands(&parse(command).0, &mut out);
        out.iter().any(|c| c == "t")
    };
    let split = [
        "A=1 !", "A=1 if", "A=1 {", "A=1 time", "A=1 time -p", "A=1 coproc", "A=1 then", "A=1 while", "A=1 >f", "A=1 B[2]=3 !", "! A=1 !", ">f !", ">f if",
        "2>&1 -p", "true; -p", "true; --", "! -p", "if --", "{ -p", "time -p -p", "time -- -p", "time -p -- --", "'!'", "\\!", "'time' -p", "$x", "$x !", "x", "x A=1",
        "declare A=1", "coproc X x", "! >f !",
    ];
    for before in split {
        assert!(has_t(&format!("{before} a[1;t;b]")), "{before}");
    }
    for command in ["a+[1;t;b]", "1a[1;t;b]", "\\a[1;t;b]", "'a'[1;t;b]"] {
        assert!(has_t(command), "{command}");
    }
    let joined = [
        "", "A=1", "A=1 B[2]=3", ">f", ">f 2>&1", ">f A=1", "!", "! !", "! >f", "! A=1", "if", "if !", "while", "{", "time", "time -p", "time --", "time -p --",
        "time !", "time time -p", "coproc", "coproc X", "coproc >f", "if :; then", "for x do", "function f {", "x;", "(", "x &&",
    ];
    for before in joined {
        assert!(!has_t(&format!("{before} a[1;t;b]")), "{before}");
    }
}

/// 索引的讀法不同時，三種都要產生；相同時只有一種。
#[test]
fn every_reading_of_an_index() {
    let read = |command: &str, shell| {
        let list = readings(command, shell).into_iter().map(|r| {
            let mut out = Vec::new();
            commands(&r.items, &mut out);
            out
        });
        list.collect::<Vec<_>>()
    };
    assert_eq!(read("a[1;t;b] c", ShellKind::Bash), [vec!["a[1;t;b] c"], vec!["a[1", "t", "b] c"]]);
    assert_eq!(read("x a[1;t;b] c", ShellKind::Bash), [vec!["x a[1", "t", "b] c"], vec!["x a[1;t;b] c"]]);
    assert_eq!(read("a[1;t] ; x b[2;u]", ShellKind::Bash).len(), 3);
    // 內層的命令也一樣
    for command in ["x $(a[1;t;b])", "x `a[1;t;b]`", "x <<E\n$(a[1;t;b])\nE", "((1 + $(a[1;t;b])))", "a\\\n[1;t;b]"] {
        assert!(read(command, ShellKind::Bash).iter().any(|r| r.contains(&"t".to_string())), "{command}");
        assert!(read(command, ShellKind::Bash).iter().any(|r| !r.contains(&"t".to_string())), "{command}");
    }
    for same in ["a[0]=1 b", "x a[0-9]*; y", "[ a = b ]; x", "x 'a[1;t;b]'", "echo ${a[1 + 2]}", "[[ a[1] == b ]]; x", "x \"a[$(y; z)]\""] {
        assert_eq!(read(same, ShellKind::Bash).len(), 1, "{same}");
    }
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
