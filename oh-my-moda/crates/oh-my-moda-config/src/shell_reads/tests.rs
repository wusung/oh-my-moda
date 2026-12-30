use super::*;
use std::path::PathBuf;

fn cwd() -> PathBuf {
    PathBuf::from("/tmp/cwd")
}

fn home() -> Option<PathBuf> {
    Some(PathBuf::from("/home/user"))
}

fn expect_reads(command: &str, expected: &[(&str, Option<u64>)]) {
    let reads = files_read(command, &cwd(), home().as_deref()).unwrap();
    assert_eq!(
        reads.len(),
        expected.len(),
        "command: {command}\nreads: {reads:?}"
    );
    for (read, (exp_path, exp_line)) in reads.iter().zip(expected.iter()) {
        assert_eq!(read.path, PathBuf::from(exp_path), "command: {command}\nreads: {reads:?}");
        assert_eq!(read.first_line, *exp_line, "command: {command}");
    }
}

fn expect_err(command: &str) {
    let result = files_read(command, &cwd(), home().as_deref());
    assert!(result.is_err(), "command: {command}\nresult: {result:?}");
}

#[test]
fn read_triggers() {
    expect_reads("cat f", &[("/tmp/cwd/f", None)]);
    expect_reads("cat -n f", &[("/tmp/cwd/f", None)]);
    expect_reads("bat f", &[("/tmp/cwd/f", None)]);
    expect_reads("nl f", &[("/tmp/cwd/f", None)]);
    expect_reads("head f", &[("/tmp/cwd/f", None)]);
    expect_reads("head -n 5 f", &[("/tmp/cwd/f", None)]);
    expect_reads("head -n5 f", &[("/tmp/cwd/f", None)]);
    expect_reads("head -5 f", &[("/tmp/cwd/f", None)]);
    expect_reads("head --lines=5 f", &[("/tmp/cwd/f", None)]);
    expect_reads("head --lines 5 f", &[("/tmp/cwd/f", None)]);
    expect_reads("head f -n 5", &[("/tmp/cwd/f", None)]);
    expect_reads("tail -n 20 f", &[("/tmp/cwd/f", None)]);
    expect_reads(r#"sed -n '1,5p' f"#, &[("/tmp/cwd/f", Some(1))]);
    expect_reads("sed -n 5p f", &[("/tmp/cwd/f", Some(5))]);
    expect_reads("sed --quiet 5p f", &[("/tmp/cwd/f", Some(5))]);
    expect_reads("sed -ne 1p f", &[("/tmp/cwd/f", Some(1))]);
    expect_reads("grep -n x f", &[("/tmp/cwd/f", None)]);
    expect_reads("grep -A 3 x f", &[("/tmp/cwd/f", None)]);
    expect_reads("grep time f", &[("/tmp/cwd/f", None)]);
    expect_reads("rg x f", &[("/tmp/cwd/f", None)]);
    expect_reads("FOO=bar cat f", &[("/tmp/cwd/f", None)]);
    expect_reads(r#"FOO='a b' cat f"#, &[("/tmp/cwd/f", None)]);
    expect_reads(r#"cat 'f'"#, &[("/tmp/cwd/f", None)]);
    expect_reads(r#"\cat f"#, &[("/tmp/cwd/f", None)]);
    expect_reads("(cat f)", &[("/tmp/cwd/f", None)]);
    expect_reads("cat f; echo x", &[("/tmp/cwd/f", None)]);
    expect_reads("echo x && cat f", &[("/tmp/cwd/f", None)]);
    expect_reads("cat f && cat g", &[("/tmp/cwd/f", None), ("/tmp/cwd/g", None)]);
    expect_reads("head -n 5 f && head -n 5 g", &[("/tmp/cwd/f", None), ("/tmp/cwd/g", None)]);
    expect_reads("(cat f; { cat g; })", &[("/tmp/cwd/f", None), ("/tmp/cwd/g", None)]);
    expect_reads("cat f &", &[("/tmp/cwd/f", None)]);
    expect_reads("cat f # note", &[("/tmp/cwd/f", None)]);
    // 引號內的 `~/` 不展開，當成相對路徑。
    expect_reads(r#"cat "~/f""#, &[("/tmp/cwd/~/f", None)]);
    // bare `~/` 展開。
    expect_reads("cat ~/f", &[("/home/user/f", None)]);
}

#[test]
fn read_does_not_trigger() {
    expect_err("head -c 100 f");
    expect_err("tail -c 100 f");
    expect_err("tail -n +3 f");
    expect_err("head -q f");
    expect_err("head -n 0 f");
    expect_err("cat -A f");
    expect_err("cat -- f");
    expect_err(r#"sed -n '5,$p' f"#);
    expect_err(r#"sed -n '/x/p' f"#);
    expect_err("sed 1,5p f");
    expect_err("sed -i s/a/b/ f");
    expect_err("sed -n -e 1p f");
    expect_err("sed -en 1p f");
    expect_err("sed -e 1p f");
    expect_err("sed -E 5p f");
    expect_err("sed -ne -E 1p f");
    expect_err("sed -n 1,+3p f");
    expect_err("grep -c f");
    expect_err("grep -v f");
    expect_err("grep -- f");
    expect_err("grep -c x f");
    expect_err("grep -l x f");
    expect_err("grep x f g");
    expect_err("grep x* f");
    expect_err(r#"grep "a\|b" f"#);
    expect_err("less f");
    expect_err("more f");
    expect_err("awk 1 f");
    expect_err("wc -l f");
    expect_err("/bin/cat f");
    expect_err("timeout 5 cat f");
    expect_err("cat f g");
    expect_err("cat f | head");
    expect_err("cat f > /dev/null");
    expect_err("cat f 2>&1");
    expect_err("cat < f");
    expect_err("cat f || true");
    expect_err("cat $PWD/f");
    expect_err("cat $(echo f)");
    expect_err("cat f*");
    expect_err("cd sub && cat ../f");
    expect_err("cat f; ls");
    expect_err("cat f && grep x g");
    expect_err("grep -n x f; echo x");
    expect_err("cat f; false");
    expect_err("x=$(ls) cat f");
    expect_err("! cat f");
    expect_err("time cat f");
    expect_err("cat f & cat g");
    expect_err("cat f & cat g &");
    expect_err("cat f & cat g;");
    expect_err("(cat f & cat g)");
    expect_err("(grep x f)");
    expect_err("echo x");
    expect_err("echo x; true");
    expect_err(r#"grep "$x" f"#);
    expect_err("if true; then cat f; fi");
    expect_err("cat f | cat");
    expect_err("bash -c 'cat f'");
    expect_err("echo $(cat f)");
    // `~user/f` 不展開。
    expect_err("cat ~user/f");
}

#[test]
fn extra_cases() {
    expect_reads(r#"cat "a b.txt""#, &[("/tmp/cwd/a b.txt", None)]);
    expect_reads(r#"cat a\ b.txt"#, &[("/tmp/cwd/a b.txt", None)]);
    expect_reads(r#"{ cat f; }"#, &[("/tmp/cwd/f", None)]);
    // 結尾的 `;`、`&` 與換行不影響判定。
    for end in [" &", " &\n", ";", "\n"] {
        expect_reads(&format!("cat f{end}"), &[("/tmp/cwd/f", None)]);
        expect_reads(&format!("grep x f{end}"), &[("/tmp/cwd/f", None)]);
    }
    expect_reads("( (cat f); (cat g; (cat h)))", &[("/tmp/cwd/f", None), ("/tmp/cwd/g", None), ("/tmp/cwd/h", None)]);
}

#[test]
fn command_too_long_and_control_character() {
    let long: String = std::iter::repeat('a').take(10_001).collect();
    expect_err(&long);
    expect_err("cat f\x01g");
}

#[test]
fn home_is_none_when_expansion_needed() {
    assert_eq!(files_read("cat ~/f", &cwd(), None), Err("no-home"));
    // 對照：不需要展開時不受影響。
    assert!(files_read("cat f", &cwd(), None).is_ok());
}
