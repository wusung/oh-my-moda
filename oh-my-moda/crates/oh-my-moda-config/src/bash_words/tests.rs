use super::*;

fn words(cmd: &str) -> Vec<String> {
    split_words(cmd).unwrap_or_else(|e| panic!("{cmd:?}: {e:?}")).iter().map(Word::text).collect()
}

fn segments(cmd: &str) -> Vec<(String, Quote)> {
    let words = split_words(cmd).unwrap();
    assert_eq!(words.len(), 1, "{cmd}");
    words[0].segments.iter().map(|s| (s.text.clone(), s.quote)).collect()
}

#[test]
fn splits_on_space_and_tab_only() {
    assert_eq!(words("  touch \t a  b "), ["touch", "a", "b"]);
    assert_eq!(words("touch a\u{a0}b c\u{3000}d"), ["touch", "a\u{a0}b", "c\u{3000}d"]);
    assert!(words(" \t").is_empty());
}

#[test]
fn records_quote_of_each_segment() {
    let seg = |t: &str, q| (t.to_string(), q);
    assert_eq!(
        segments(r#"a'b*'"c d"\*e"#),
        [seg("a", Quote::None), seg("b*", Quote::Single), seg("c d", Quote::Double), seg("*", Quote::Escaped), seg("e", Quote::None)]
    );
    assert_eq!(segments("''"), [seg("", Quote::Single)]);
    assert_eq!(segments(r#""""#), [seg("", Quote::Double)]);
    assert_eq!(segments("'a''b'"), [seg("a", Quote::Single), seg("b", Quote::Single)]);
}

#[test]
fn double_quote_backslash_escapes_only_special_characters() {
    assert_eq!(words(r#""\$x \` \" \\ \q \*""#), [r#"$x ` " \ \q \*"#]);
    assert_eq!(words(r"'\$x \q'"), [r"\$x \q"]);
}

#[test]
fn rejects_what_it_cannot_classify() {
    for cmd in [
        "a | b", "a & b", "a; b", "a < b", "a > b", "(a)", "{ a; }", "a{b,c}", "a\nb", "echo $x", "echo `x`", "echo \"$x\"",
        "echo \"`x`\"", "echo \"$(x)\"", "echo $'x'", "echo $\"x\"", "a \\\nb", "a \"\\\nb\"", "# x", "a # x", "a \\", "a 'b", "a \"b",
        "a \"b\\", "a\rb", "a\u{b}b", "a '\0'", "a \"\u{1}\"", "a \\\u{7f}",
    ] {
        assert!(split_words(cmd).is_err(), "{cmd:?}");
    }
}

/// 與真的 shell 對照：同一組字詞交給 `printf '%s\0'`，結果必須逐位元組相同。
#[cfg(unix)]
#[test]
fn matches_real_shells() {
    let args = [
        r#"plain "double q" 'single q'"#,
        r#"a"b"'c'\d """#,
        r#"'' "" x"#,
        r#""\$HOME \`id\` \" \\ \q \' \* \n""#,
        r#"'\$HOME \q "' '\'"#,
        r#"\$HOME \`x\` \" \' \\ \  \; \| \* \~"#,
        r##"a#b "#c" \#d '#e'"##,
        "a\u{a0}b c\u{3000}d \u{2003}e é中",
        "a\t\tb \t c",
        "'line1\nline2' \"x\ny\"",
        r#"'*' "?" '[a]' '~' "~/x" x~"#,
        r#"a=b --opt='v w' -x"y z" !"#,
        r#""a"\ "b" '$x'"y""#,
    ];
    for shell in ["bash", "sh"] {
        for arg in args {
            let cmd = format!("printf '%s\\0' {arg}");
            let out = std::process::Command::new(shell).arg("-c").arg(&cmd).current_dir("/").output().expect("spawn shell");
            assert!(out.status.success(), "{shell}: {cmd}");
            let actual: Vec<_> = String::from_utf8(out.stdout).unwrap().split_terminator('\0').map(str::to_string).collect();
            assert_eq!(words(&cmd)[2..], actual, "{shell}: {cmd}");
        }
    }
}

/// SA-314：只取最後一個命令；引號內的分隔符號是一般文字，結尾的分隔符號不算。
#[test]
fn last_command_skips_earlier_commands() {
    let last = |cmd: &str| -> Option<Vec<String>> { Some(last_command(cmd).ok()?.iter().map(Word::text).collect()) };
    let words = |list: &[&str]| Some(list.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    for cmd in ["b 'x;y'", "a|b 'x;y'", "a && b 'x;y'", "a; b 'x;y' ; ", "a &\nb \"x;y\"\n", "a '|' ||b x\\;y"] {
        assert_eq!(last(cmd), words(&["b", "x;y"]), "{cmd}");
    }
    assert_eq!(last(""), words(&[]));
    for cmd in ["a $x; b", "(a); b", "a; b > f", "a; 'b"] {
        assert_eq!(last(cmd), None, "{cmd}");
    }
}
