use super::*;
use crate::bash_words::split_words;
use crate::permission::fs_command::Arg;

/// `cmd` 為 `sed` 之後的引數。
fn safe(cmd: &str) -> bool {
    let args: Vec<Arg> = split_words(cmd).unwrap_or_else(|e| panic!("{cmd}: {e:?}")).iter().map(Arg::new).collect();
    is_safe(&args.iter().map(Arg::piece).collect::<Vec<_>>())
}

fn all(expected: bool, cmds: &[&str]) {
    for c in cmds {
        assert_eq!(safe(c), expected, "{c}");
    }
}

#[test]
fn accepts_known_safe_scripts() {
    for s in [
        "", "p", "$p", "1,5p", "1 , 5 ! p", "2,+3d", "2,~4d", "0~3d", "/a/,/b/d", "0,/a/Id", "\\|a/b|d", "=;l;l 5;q;q3;Q 1",
        "s/a/b/", "s/a/b/gI2p", "s|/usr|/opt|g; s,a,b,", "s/[0-9]*/x/", "s/[]^]*/x/", "s/[[:alpha:]_]\\{2\\}/&\\n/", "s/a\\/w b/e/",
        "s/[\\t ]*$//", "s/\\(a\\)/\\1/", "y/abc/wer/", "y,/,e,", ":a;N;$!ba;s/\\n/ /g", "$!{N;ba}", "/x/{s/a/b/;p}", "/x/ { p } # w x",
        "# e id\np", "$a foo; w x", "1i hello } e", "/x/c new\np", "G;h;H;x;n;N;D;P;g;z;F", "tend;s/a/b/;:end", "s/e/w/",
    ] {
        assert!(script::is_safe(s), "{s:?}");
    }
}

#[test]
fn rejects_exec_and_file_commands() {
    for s in [
        "e", "e id", "1e id", "$!e id", "/x/e id", "p;e id", "p\ne id", "{e id}", "p}e id", "s/a/b/e", "s/a/b/ge", "s/a/b/2pe", "s/a/b/w x",
        "s/a/b/gw x", "s/a/b/ w x", "s,a,b,e", "s/a/b/;e", "w x", "w lnk/x", "W x", "r x", "R x", "1,2w x", "\\|a|w x", "/a/Iw x",
        "/a\\/b/w x", "# c\nw x", "a foo\ne id", ":a\ne id", "ba;e id", "ba};e id", "y/a/b/;w x", "q;w x", "}w x", "s/a\\/b/c/w x",
    ] {
        assert!(!script::is_safe(s), "{s:?}");
    }
}

#[test]
fn rejects_ambiguous_or_unknown() {
    for s in [
        "s/[/]/x/", "s/[^]/]*/x/", "s/[/]/w x/", "/[/]e id/p", "s/[\\/]/x/", "s/[\\]/]e/", "s/[a/b/", "s/a/b", "s/a", "/a", "y/a/b", "s/a\nb/c/", "s\\a\\b\\",
        "saxbx", "s a b ", "s中a中b中", "a", "a\\", "a\\\ntext", "a foo\\\nbar", "$a\\text", ":a s/x/y/", "ba}s/x;e id/y/", "b a,b", "k", "v",
        "v 4.2", "L", "pp", "p q", "1!!p", "1,p", "2,+p", "1~p", "p\u{a0}", "s/a/b/x", "s]a[b]]b]", "s/[[:a/:]]/x/", "s:[[:alpha:]]:x:", "1", "\\",
    ] {
        assert!(!script::is_safe(s), "{s:?}");
    }
}

#[test]
fn finds_scripts_in_every_option_form() {
    all(true, &["p f", "-n p f", "-ne p f", "-n -e p -e d f", "-e p -- f", "-- p f", "f -e p", "--expression=p f", "--expr p f", "-nEep f"]);
    all(false, &[
        "'w x' f", "-n 'w x' f", "-n -- 'w x' f", "-e p -e 'w x' f", "-ne 'w x' f", "'-new x' f", "'-ew x' f", "f -e 'w x'", "'--expression=w x' f",
        "--expression 'w x' f", "'--e=w x' f", "--exp 'w x' f", "-e 'a\\' -e 'w x' f", "-e", "--expression", "-n", "",
    ]);
}

#[test]
fn script_files_and_unknown_options_are_refused() {
    all(false, &[
        "-f s f", "-fs f", "-nf s f", "--file=s f", "--file s f", "--fi=s f", "--f=s f", "-e p -f s", "-l 5 p f", "-b p f", "--posix p f",
        "--debug p f", "--s p f", "--quiet=1 p f", "--nope p f", "-k p f", "-n~ p",
    ]);
    all(true, &["--quiet p f", "--qui p f", "-s -u -z -r -E p f", "--sandbox p f", "--follow-symlinks p f"]);
}

#[test]
fn in_place_suffix() {
    all(true, &["-i s/a/b/ f", "-i.bak s/a/b/ f", "-ni p f", "--in-place s/a/b/ f", "--in-place=.bak s/a/b/ f", "-ie s/a/b/ f"]);
    all(false, &["-i'b/*' s/a/b/ f", "-i../x s/a/b/ f", "-i'*' s/a/b/ f", "-ni/x p f", "--in-place=b/x p f", "'--in=*' p f", "-i 'w x' f", "-ie 'w x' f"]);
}

#[test]
fn unquoted_tilde_script_is_refused() {
    all(false, &["~/x/p f", "-e ~/x/p f"]);
}
