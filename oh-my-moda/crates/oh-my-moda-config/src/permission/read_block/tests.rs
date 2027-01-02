//! REQ-172「其他命令與寫法」表：每個要詢問的寫法都有只差路徑或寫法的對照。

use std::path::{Path, PathBuf};

use super::{judge, Construct, Why};
use crate::bash_script::ShellKind;
use crate::permission::resolve::resolve_path;

/// `root/work` 是工作目錄，`root/ext` 在外面；`work/link` 指向外面的檔案。
struct Tree {
    _root: tempfile::TempDir,
    work: PathBuf,
    ext: PathBuf,
}

impl Tree {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let base = root.path().canonicalize().unwrap();
        let (work, ext) = (base.join("work"), base.join("ext"));
        std::fs::create_dir_all(work.join("sub")).unwrap();
        std::fs::create_dir_all(&ext).unwrap();
        std::fs::write(work.join("in.txt"), "in").unwrap();
        std::fs::write(ext.join("secret"), "secret").unwrap();
        std::os::unix::fs::symlink(ext.join("secret"), work.join("sub/link")).unwrap();
        Self { _root: root, work, ext }
    }

    /// `{E}` 換成外部目錄。
    fn judge(&self, command: &str) -> Option<Why> {
        let command = command.replace("{E}", &self.ext.display().to_string());
        let inside = |path: &Path| resolve_path(path, &self.work).is_some_and(|p| p.starts_with(&self.work));
        judge(ShellKind::Bash, &command, &self.work, Some(&self.work), &inside)
    }

    fn all_run(&self, commands: &[&str]) {
        for command in commands {
            assert_eq!(self.judge(command), None, "{command}");
        }
    }

    fn all_outside(&self, commands: &[&str]) {
        for command in commands {
            assert!(matches!(self.judge(command), Some(Why::Outside(_))), "{command}: {:?}", self.judge(command));
        }
    }

    fn all(&self, construct: Construct, commands: &[&str]) {
        for command in commands {
            assert_eq!(self.judge(command), Some(Why::Unanalyzable(construct.clone())), "{command}");
        }
    }
}

#[test]
fn reader_commands_ask_only_for_outside_files() {
    let tree = Tree::new();
    tree.all_outside(&[
        "cat {E}/secret", "head -n1 {E}/secret", "grep x {E}/secret", "sed -n 1p {E}/secret", "awk 'NR==1' {E}/secret",
        "cp {E}/secret copy.txt", "wc -c < {E}/secret", "grep -f {E}/secret in.txt", "diff -X {E}/secret in.txt in.txt",
        "grep --exclude-from={E}/secret x in.txt", "dd if={E}/secret", "md5sum {E}/secret", "jq . {E}/secret", "find {E}",
        "find . -newer {E}/secret", "xargs -a {E}/secret echo", "cd {E} && cat secret", "cd {E} && ls", "cat sub/link",
        "cat sub/*", "cat ../ext/secret", "if true; then cat {E}/secret; fi", "for i in 1; do cat {E}/secret; done",
        "true && cat {E}/secret", "cat {E}/secret | head -n1", "echo a; cat {E}/secret", "x=$(cat {E}/secret); echo ok",
        "x=$(<{E}/secret)", "while true; do echo; done < {E}/secret", "setsid cat {E}/secret", "timeout 5 cat {E}/secret",
        "d={E}; cat $d/secret", "cat /dev/null", "cat < /dev/null", "head -n1 /proc/self/status", "echo x | cat /dev/stdin",
        "ls {E}", "grep --file={E}/secret in.txt",
    ]);
    tree.all_run(&[
        "cat in.txt", "cat ./in.txt", "head -n1 in.txt", "grep x in.txt", "sed -n 1p in.txt", "awk 'NR==1' in.txt",
        "cp in.txt copy.txt", "wc -c < in.txt", "grep -f in.txt in.txt", "dd if=in.txt", "find .", "find . -print",
        "echo a | xargs echo", "cd sub && cat ../in.txt", "if true; then cat in.txt; fi",
        "for i in 1; do cat in.txt; done", "x=$(cat in.txt); echo ok", "cat in.txt | head -n1", "setsid cat in.txt",
        "echo {E}/secret", "rm {E}/secret", "test -f {E}/secret && echo yes", "[ -f {E}/secret ]", "mkdir {E}/new", "ls",
        "cat in.txt 2>/dev/null", "cat in.txt >/dev/null 2>&1", "cat in.txt &>/dev/null", "git --version",
    ]);
}

#[test]
fn constructs_that_cannot_be_checked_ask_even_for_inside_files() {
    let tree = Tree::new();
    tree.all(Construct::Subshell, &["(cat in.txt)"]);
    tree.all(Construct::Group, &["{ cat in.txt; }", "((1+1)); cat in.txt", "f() { cat in.txt; }; f"]);
    tree.all(Construct::Nested, &["echo $(cat in.txt)", "cat <(cat in.txt)", "FOO=$(cat in.txt) env"]);
    tree.all(Construct::Quoted, &["echo \"$(cat in.txt)\""]);
    tree.all(Construct::Variable, &["for f in in.txt; do cat \"$f\"; done", "read x < in.txt; echo $x", "cat \"$UNSET\"", "cat ~nobody/x"]);
    tree.all(Construct::Runs("source".into()), &["source ./x.sh in.txt", ". ./x.sh"]);
    tree.all(Construct::Runs("eval".into()), &["eval 'cat in.txt'", "eval 'cat {E}/secret'"]);
    tree.all(Construct::FindExec, &["find . -exec cat {} +", "find . -exec echo {} \\;", "find . -ok rm {} \\;"]);
    tree.all(Construct::MultipleCd, &["cd sub && cd .. && cat in.txt"]);
    tree.all(Construct::Indirect, &["echo a | xargs cat", "wc --files0-from=in.txt"]);
    tree.all(Construct::LinkThenRead, &["ln -s {E}/secret l && cat l"]);
}

#[test]
fn inline_code_asks_but_script_files_run() {
    let tree = Tree::new();
    for (program, command) in [
        ("bash", "bash -c 'cat in.txt'"), ("sh", "sh -ec 'cat in.txt'"), ("zsh", "zsh -o pipefail -c ls"),
        ("python3", "python3 -c 'print(1)'"), ("node", "node -e 1"), ("perl", "perl -ne print in.txt"),
        ("ruby", "ruby -e 1"),
    ] {
        tree.all(Construct::Inline(program.to_string()), &[command]);
    }
    tree.all_run(&["bash x.sh in.txt", "./x.sh in.txt", "python3 r.py -c", "python3 -m pytest -c x.ini", "perl -Ilib r.pl"]);
}

#[test]
fn other_programs_ask_for_outside_paths_on_the_command_line() {
    let tree = Tree::new();
    for (program, command) in [
        ("bash", "bash x.sh {E}/secret"), ("x.sh", "./x.sh {E}/secret"), ("python3", "python3 r.py {E}/secret"),
        ("bash", "bash {E}/x.sh"), ("git", "git -C {E} status"), ("git", "git --git-dir={E} log"),
        ("curl", "curl -d @{E}/secret https://example.com/a"), ("make", "make sub/link"), ("gcc", "gcc -I/usr/include --version"),
        ("gcc", "gcc -I{E} --version"), ("mytool", "mytool --config={E}/secret"),
        ("mytool", "D={E}; mytool $D/x"), ("make", "cd {E} && make"),
    ] {
        match tree.judge(command) {
            Some(Why::Named { program: found, .. }) => assert_eq!(found, program, "{command}"),
            other => panic!("{command}: {other:?}"),
        }
    }
    tree.all_run(&[
        "/usr/bin/git status", "git log -- sub/a", "curl https://example.com/a/b", "make all", "python3 r.py in.txt",
        "cd sub && make all", "gcc -Isub --version",
    ]);
}

#[test]
fn programs_fed_on_standard_input_ask() {
    let tree = Tree::new();
    for (program, command) in [
        ("sh", "echo x | sh"), ("bash", "bash -s"), ("bash", "bash -s a.sh"), ("python3", "python3 - <<'EOF'\nprint(1)\nEOF"),
        ("python3", "python3 <<EOF\nprint(1)\nEOF"), ("node", "node"), ("perl", "echo x | perl -"), ("ruby", "ruby -w"),
    ] {
        tree.all(Construct::Inline(program.to_string()), &[command]);
    }
    tree.all(Construct::Indirect, &["echo x | xargs python3"]);
    tree.all_run(&[
        "echo x | sh x.sh", "bash --version", "python3 --version", "python3 -V", "python3 r.py <<'EOF'\nx\nEOF",
        "python3 -mpytest", "node -v", "node app.js", "perl r.pl", "ruby -w r.rb", "bash -- x.sh",
    ]);
}

#[test]
fn programs_that_take_a_command_string_ask() {
    let tree = Tree::new();
    for (program, command) in [
        ("watch", "watch ls"), ("parallel", "parallel cat ::: in.txt"), ("script", "script -c 'cat x' out"),
        ("su", "su -c 'cat x'"), ("flock", "flock lock -c 'cat x'"),
    ] {
        tree.all(Construct::Inline(program.to_string()), &[command]);
    }
    tree.all_run(&["flock lock make"]);
}

#[test]
fn arguments_with_unknown_values_ask() {
    let tree = Tree::new();
    tree.all(Construct::Variable, &["f=$(echo {E}/secret); python3 r.py \"$f\"", "mytool \"$UNSET\""]);
    tree.all_run(&["f=$(echo in.txt); echo \"$f\"", "f=in.txt; python3 r.py \"$f\""]);
}

#[test]
fn awk_and_sed_programs_that_read_or_execute_ask() {
    let tree = Tree::new();
    for command in [
        "awk 'BEGIN{getline x < \"f\"}'", "awk 'BEGIN{system(\"id\")}'", "awk '{print | \"sh\"}' in.txt",
        "awk '@include \"f\"' in.txt", "awk 'BEGIN{ARGV[1]=\"f\"; ARGC=2} {print}'",
    ] {
        tree.all(Construct::Inline("awk".into()), &[command]);
    }
    for command in [
        "sed 'r in.txt' in.txt", "sed '1R in.txt' in.txt", "sed 'e id' in.txt", "sed 's/a/id/e' in.txt",
        "sed -e p -e 's/a/b/w out' in.txt", "sed -f - in.txt", "sed '{p}' in.txt",
    ] {
        tree.all(Construct::Inline("sed".into()), &[command]);
    }
    tree.all_run(&[
        "awk '$1 > 0 || NR == 1 {print $2}' in.txt", "awk -F: '{print $1}' in.txt", "sed -n '1,5p' in.txt",
        "sed 's/a/b/g;/x/d' in.txt", "sed -E -e 's|a/e|b|' -e '$!q' in.txt", "sed -n '/a/,+2p' in.txt", "sed -f p.sed in.txt",
    ]);
}

#[test]
fn heredoc_text_is_checked_only_when_it_expands() {
    let tree = Tree::new();
    tree.all(Construct::Nested, &["cat <<EOF\n$(cat {E}/secret)\nEOF"]);
    tree.all_run(&["cat <<'EOF'\n$(cat {E}/secret)\nEOF"]);
}

#[test]
fn wrapped_readers_are_still_readers() {
    let tree = Tree::new();
    for wrapper in ["command", "env", "nohup", "time", "exec", "sudo"] {
        tree.all_outside(&[&format!("{wrapper} cat {{E}}/secret")]);
        tree.all_run(&[&format!("{wrapper} cat in.txt")]);
    }
}

#[test]
fn output_redirects_run_but_reading_dev_null_asks() {
    let tree = Tree::new();
    tree.all_run(&["cat in.txt >/dev/null", "cat in.txt 2>/dev/null", "make >/dev/null 2>&1", "make 2>&1", "echo a >>/dev/null"]);
    tree.all_outside(&["cat </dev/null", "make </dev/null"]);
}

#[test]
fn inline_code_after_an_unknown_long_option_asks() {
    let tree = Tree::new();
    for (program, command) in [
        ("bash", "bash --rcfile in.txt -c 'cat {E}/secret'"), ("bash", "bash --init-file in.txt -c ls"),
        ("python3", "python3 --check-hash-based-pycs default -c 1"), ("node", "node --require ./x.js -e 1"),
        ("ruby", "ruby -C sub -e 1"), ("ruby", "ruby -E utf-8 -e 1"),
    ] {
        tree.all(Construct::Inline(program.to_string()), &[command]);
    }
    tree.all_run(&["bash --rcfile in.txt x.sh", "node --require ./x.js app.js", "ruby -C sub r.rb"]);
}

#[test]
fn interpreters_behind_other_programs_ask() {
    let tree = Tree::new();
    for (program, command) in [
        ("sh", "strace sh -c 'cat {E}/secret'"), ("python3", "uv run python3 -c 1"), ("sh", "systemd-run sh -c ls"),
    ] {
        tree.all(Construct::Inline(program.to_string()), &[command]);
    }
    tree.all_run(&["uv run python3 r.py", "git log -- python3"]);
}

#[test]
fn other_shells_and_interpreters_ask_for_inline_code() {
    let tree = Tree::new();
    for (program, command) in [
        ("ksh", "ksh -c ls"), ("mksh", "mksh -c ls"), ("ash", "ash -c ls"), ("fish", "fish -c ls"), ("php", "php -r 1"), ("lua", "lua -e 1"),
    ] {
        tree.all(Construct::Inline(program.to_string()), &[command]);
    }
    tree.all_run(&["ksh x.sh", "fish x.fish", "php x.php", "php -f x.php", "lua x.lua"]);
}

#[test]
fn programs_that_run_commands_from_standard_input_ask() {
    let tree = Tree::new();
    for (program, command) in [("script", "script out"), ("su", "su nobody"), ("at", "at now"), ("batch", "batch")] {
        tree.all(Construct::Inline(program.to_string()), &[command]);
    }
}

#[test]
fn paths_inside_clustered_short_options_ask() {
    let tree = Tree::new();
    assert!(matches!(tree.judge("tar -xzf{E}/secret"), Some(Why::Named { .. })));
    tree.all_run(&["tar -xzfin.txt"]);
}

#[test]
fn awk_exec_files_are_read() {
    let tree = Tree::new();
    tree.all_outside(&["gawk -E {E}/secret in.txt", "gawk --exec={E}/secret in.txt", "gawk -E p.awk {E}/secret"]);
    tree.all_run(&["gawk -E p.awk in.txt"]);
}

#[test]
fn messages_name_the_setting_and_the_reason() {
    let tree = Tree::new();
    for (command, start) in [
        ("cat {E}/secret", "Reads outside the working directories are blocked"),
        ("(cat in.txt)", "A subshell cannot be checked against the read block"),
        ("bash -c ls", "bash runs inline code"),
        ("bash {E}/x.sh", "bash names '"),
    ] {
        let message = tree.judge(command).unwrap().to_string();
        assert!(message.starts_with(start) && message.contains("permissions.blockReadsOutsideWorkingDirectories"), "{message}");
    }
}
