//! D-194：dash 與 bash 解讀不同的寫法。`sh` 可能是任一種，任一種會刪除關鍵路徑就算。
//!
//! 只驗證判定結果，不執行任何命令。

use std::time::{Duration, Instant};

use super::inline::{all_critical, fixture, is_critical, none_critical, wrapped, SHELLS};

/// 看不懂或超過上限時從嚴。
#[test]
fn unreadable_scripts_that_remove_are_critical() {
    all_critical(&["sh -c 'rm -rf \"x'", "sh -c 'a; /bin/rm x $('", "bash -c 'rmdir \"x'", "find . -exec sh -c 'rm \"x' \\;", "sh -c \"rm '$D\""]);
    none_critical(&["sh -c 'echo \"x'", "sh -c 'echo \"perform'"]);
    let fx = fixture();
    let deep = (0..16).fold("rm -rf sub".to_string(), |c, _| wrapped(&c));
    let start = Instant::now();
    assert!(is_critical(&fx, &deep), "內容過多時從嚴");
    assert!(start.elapsed() < Duration::from_secs(3), "{:?}", start.elapsed());
}

/// 內層的語法由命令名稱決定。
#[test]
fn the_script_is_read_by_its_own_shell() {
    let fx = fixture();
    // dash 中 `$'…'` 是 `$` 加單引號字串，`\'` 不是跳脫；`&>` 是背景執行
    for script in ["'echo $'\\''\\'\\''; rm -rf ~; echo '\\'''\\'''", "'echo a &>f rm -rf ~'"] {
        for shell in ["sh", "dash", "ksh", "zsh", "/bin/sh", "bash --posix"] {
            assert!(is_critical(&fx, &format!("{shell} -c {script}")), "{shell} -c {script}");
        }
    }
    none_critical(&["bash -c 'echo a &>f rm -rf ~'", "sh -c 'echo \"a &>f rm -rf ~\"'", "sh -c 'cargo test &> log; rm -rf sub'", "cargo test &> log; rm -rf sub"]);
    all_critical(&["sh -c 'echo $(a &>f rm -rf ~)'", "sh -c '(a &>>f b &>f rm -rf ~)'", "echo a &>f rm -rf ~"]);
    let _alone = super::alone();
    let start = Instant::now();
    assert!(!is_critical(&fx, &"y &>f a ".repeat(20_000)));
    assert!(start.elapsed() < Duration::from_secs(10), "{:?}", start.elapsed());
}

/// bash 5.3 的 `${ 命令; }`、`${| 命令; }` 與 `$(…)` 同級，但在目前的 shell 執行。
#[test]
fn brace_command_substitutions() {
    all_critical(&[
        "echo ${ rm -rf ~; }", "echo ${| rm -rf ~; }", "echo \"${ rm -rf ~; }\"", "x=${ rm -rf ~; }", "echo > ${ rm -rf ~; }", "bash -c 'x=${ rm -rf ~; }'",
        "bash -c 'echo ${| rm -rf ~; }'", "sh -c 'echo ${ rm -rf ~; }'", "bash -c \"echo ${ rm -rf ~; }\"", "echo ${ bash -c 'rm -rf ~'; }",
        "D=sub; echo ${ D=; }; rm -rf \"$D\"/*", "cd sub; echo ${ cd ..; }; rm -rf .", "echo ${ HOME=/; }; rm -rf \"$HOME/usr\"",
        "echo \"${x:-${ rm -rf ~; }}\"", "echo ${ echo ${ rm -rf ~; }; }", "echo $(echo ${ rm -rf ~; })", "for x in ${ rm -rf ~; }; do a; done",
        "echo ${ { rm -rf ~; }; }", "echo $((1 + ${ rm -rf ~; }))",
    ]);
    fixture().protected(&["echo ${ touch .git/x; }", "bash -c 'echo ${ touch .git/x; }'"]);
    none_critical(&["echo ${ rm -rf sub; }", "bash -c 'x=${ rm -rf sub; }'", "D=sub; echo $(D=); rm -rf \"$D\"/*", "echo '${ rm -rf ~; }'", "echo ${x} ${#x} ${x:- rm -rf ~}"]);
    // 巢狀時不能成倍變慢
    let fx = fixture();
    for (open, close) in [("echo ${ ", "; }"), ("echo ${ echo $(", "); }"), ("echo \"${x:-${ ", "; }}\"")] {
        let start = Instant::now();
        assert!(is_critical(&fx, &format!("{}rm -rf ~{}", open.repeat(30), close.repeat(30))), "{open}");
        assert!(start.elapsed() < Duration::from_secs(5), "{open} {:?}", start.elapsed());
    }
}

/// 只有外層或內層是 bash 時才會展開的寫法。
/// 內嵌腳本中之後才執行的文字；腳本太長或太深時，由內層各自檢查。
#[test]
fn text_run_later_inside_scripts() {
    let fx = fixture();
    for command in ["eval 'touch .git/x'", "trap 'touch .git/x' EXIT", "x='a[$(touch .git/x)]'; ((x))", "cd .git; eval 'touch x'"] {
        let quoted = command.replace('\'', "'\\''");
        for shell in SHELLS {
            for outer in ["", "find . -exec ", "xargs "] {
                fx.protected(&[&format!("{outer}{shell} -c '{quoted}'")]);
            }
        }
    }
    // 超過最外層往下看的總量
    let long = format!("echo {}; eval 'touch .git/x'", "a".repeat(12_000));
    fx.protected(&[&wrapped(&wrapped(&wrapped(&long)))]);
    fx.protected(&["sh -c 'eval \"$1\"' _ 'touch .git/x'", "x='touch .git/x' sh -c 'eval \"$x\"'", "sh -c \"sh -c 'cd .git; eval \\\"touch x\\\"'\""]);
}

/// 第 6 次退回的兩種寫法（`@` 在測試中代表暫存目錄，改用 `+(`），直接執行與寫在 `-c` 腳本中。
#[test]
fn commands_after_unclear_patterns_and_delimiters() {
    let fx = fixture();
    let around = |inner: &str| [format!("shopt -s extglob\necho +( #); {inner}\n)"), format!("cat <<EOF\nEO\\\nF\n# \\\n{inner}\nEOF")];
    for command in around("touch .git/x").iter().chain(&around("echo x > .git/x")) {
        fx.protected(&[command, &wrapped(command)]);
    }
    for command in around("rm -rf ~").iter().chain(&around("rm -rf /")) {
        assert!(is_critical(&fx, command) && is_critical(&fx, &wrapped(command)), "{command:?}");
    }
}

/// 第 7 次退回：算式與索引中的 `$'…'` 會先換成實際字元，再計算其中的命令替換。
#[test]
fn commands_in_encoded_arithmetic() {
    let fx = fixture();
    let around = |inner: &str| ["echo ${HOME:$'a[#]'}", "echo \"${a[$'#']}\"", "echo $[$'a[#]']", "(($'a[#]'))"].map(|c| c.replace('#', &format!("\\x24({inner})")));
    for command in around("touch .git/x") {
        fx.protected(&[&command, &wrapped(&command)]);
    }
    for command in around("rm -rf ~").iter().chain(&around("rm -rf /")) {
        assert!(is_critical(&fx, command) && is_critical(&fx, &wrapped(command)), "{command:?}");
    }
}

#[test]
fn scripts_written_with_quotes_and_braces() {
    for shell in SHELLS {
        all_critical(&[
            &format!("{shell} -c $'rm -rf ~'"), &format!("{shell} -c $'a\\nrm -rf ~'"), &format!("{shell} -c $'x; rm -rf ~'"), &format!("{shell} -c $'\\x72m -rf \\176'"),
            &format!("{shell} -c $'rm -rf ~\\0x'"), &format!("bash -c \"{shell} -c \\$'rm -rf ~'\""),
        ]);
    }
    all_critical(&[
        "{sh,-c,'rm -rf ~'}", "sh -c {'rm -rf ~',x}", "sh -c 'rm -rf \"$1\"' _ {/,a}", "bash -c '{rm,-rf,/}'", "bash -c 'sudo {rm,-rf,~}'", "bash -c \"\\$'rm' -rf ~\"",
        "bash -c 'D=sub; D[0]=; rm -rf \"$D\"/*'", "sh -c \"bash -c \\$'rm -rf $D/*'\"",
    ]);
    none_critical(&["sh -c $'rm -rf sub'", "bash -c '{rm,-rf,sub}'", "bash -c 'mv a{,.bak}'", "sh -c {'rm -rf sub',x}"]);
}

#[test]
fn bash_scripts_use_their_arguments() {
    none_critical(&[
        "bash -c 'rm -rf \"$1\"/*' _ {}", "bash -c 'rm -rf \"$1\"/*' _ sub", "bash -c 'rm -rf \"$D\"'",
        "export D=sub; bash -c 'rm -rf \"$D\"/*'", "bash -c 'rm -rf \"$0\"/*' sub", "bash -c \"$CMD\"", "bash -c 'cd logs && rm -rf a'", "bash -c 'cargo test'",
        "sh -c 'bash -c \"rm -rf \\\"\\$1\\\"/*\" _ x'",
    ]);
}
