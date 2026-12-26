//! Bash 命令：檔案指令、重新導向、複合命令、關鍵路徑。

use super::Fx;
use crate::permission::protected::{check, Hit, Session};
use serde_json::json;
use std::path::Path;

#[test]
fn file_commands_that_write_protected_paths() {
    let fx = Fx::new();
    fx.protected(&[
        "mkdir .husky", "mkdir -p -m 700 a/.vscode/b", "touch .git/hooks/q", "touch a.txt .envrc", "rm .git/index", "rm -rf .git",
        "rmdir .git/hooks", "cp a.txt .git/hooks/p", "cp -t .git a.txt", "cp --target-dir=.git a.txt", "cp a.txt .git/x -v",
        "cp x/.bashrc .", "cp x/.bashrc a.txt sub/", "cp x/.git/ sub -r", "ln -s ../a.txt .git/hooks/p", "ln -s /x/.bashrc",
        "mv .git/config x", "mv a.txt .git/config", "mv .git g", "mv x/.npmrc sub", "sed -i s/a/b/ .git/config",
        "sed -ne p -i.bak .bashrc", "sed --in-place=.b -e p a.txt .bashrc", "sed -Ei p .bashrc", "touch '.git'/x", "touch \\.git/x",
        "touch ~/.bashrc", "rm -- .bashrc", "/bin/touch .git/x", "TOUCH .git/x",
    ]);
    fx.ordinary(&[
        "cp .git/config x", "cp .git/config sub", "cp -r .git/hooks sub/h", "ln -s .git/config x", "sed -n p .git/config",
        "sed -e p .git/config", "sed -i 's/.git/x/' a.txt", "cat .git/config", "touch -r .git/config x", "touch a b", "rm -rf sub",
        "mkdir -p .github/workflows", "touch .gitignore docs/git-notes.txt mygit/x", "cp .bashrc backup", "echo touch .git/x",
        "git commit -m x", "rm -f sub/b.log", "sed -ei .git/config",
    ]);
}

#[test]
fn redirections_that_write_protected_paths() {
    let fx = Fx::new();
    fx.protected(&[
        "echo x > .git/hooks/p", "echo x >> .bashrc", "echo x >| .bashrc", "cmd &> .bashrc", "cmd &>> .bashrc", "cmd <> .bashrc",
        "cmd 2> .bashrc", "cmd >& .bashrc", "> .bashrc", "(cmd) > .bashrc", "{ cmd; } > .bashrc", "cat <<E > .bashrc\nx\nE",
        "echo x >\".git/a b\"", "cp a.txt .git/x 2>/dev/null",
    ]);
    fx.ordinary(&["cat < .bashrc", "cmd 2>&1", "cmd > out 2>/dev/null", "echo '> .bashrc'", "cat <<E\nrm -rf .git > .bashrc\nE", "cat <<< .bashrc"]);
}

#[test]
fn every_segment_of_a_compound_command_is_checked() {
    let fx = Fx::new();
    fx.protected(&[
        "a; touch .git/x", "a && touch .git/x", "a || touch .git/x", "a | touch .git/x", "a & touch .git/x", "a\ntouch .git/x",
        "(touch .git/x)", "{ touch .git/x; }", "echo $(touch .git/x)", "echo \"`touch .git/x`\"", "if a; then touch .git/x; fi",
        "for i in 1; do touch .git/x; done", "f() { touch .git/x; }; f", "case a in a) touch .git/x;; esac", "cat <(touch .git/x)",
        "touch {a,.git/x}", "touch .g*t/x", "rm -f conf/*.json", "rm -rf conf/*",
    ]);
    fx.critical(&["touch .git/x; rm -rf .", "a && (rm -rf ~)"]);
    fx.ordinary(&["a; touch b && echo c | tee d", "(cd sub && touch x)", "touch *.git", "rm -f sub/*.log", "rm conf/*.yaml"]);
}

#[test]
fn wrappers_and_assignments_are_skipped() {
    let fx = Fx::new();
    fx.protected(&[
        "A=1 B=2 touch .git/x", "command touch .git/x", "command -p -- touch .git/x", "env touch .git/x", "env -i -u A B=1 touch .git/x",
        "sudo touch .git/x", "sudo -u root -E touch .git/x", "nohup touch .git/x", "timeout 5 touch .git/x",
        "timeout -k 3 --signal=KILL 5s touch .git/x", "time touch .git/x", "time -p touch .git/x", "nice touch .git/x",
        "nice -n 5 touch .git/x", "nice -5 touch .git/x", "sudo nice env timeout 1 touch .git/x", "/usr/bin/env touch .git/x",
        "exec touch .git/x", "env -C .git touch x", "sudo -D .git touch x",
        "a[0]=1 touch .git/x", "a[0 + 1]=1 touch .git/x", "a[1;2]+=1 B=2 touch .git/x", "if a[1 | 2]=1 touch .git/x; then :; fi",
    ]);
    fx.critical(&["a[0 + 1]=1 rm -rf /", "sudo rm -rf /","env -S 'rm -rf x'", "env A=1 timeout 3 rm -rf ./*"]);
    fx.ordinary(&["command -v touch .git/x", "sudo cat .git/x", "timeout 5 grep touch .git/x", "env", "A=.git/x", "sudo -u touch cat .git/x"]);
}

/// D-225 修正輪 3：`名稱[…]` 是一個字詞或照常切開，兩種讀法都要判定。
#[test]
fn both_readings_of_an_index_are_checked() {
    let fx = Fx::new();
    fx.protected(&[
        "true; -p a[1;touch .git/x;b]", "A=1 ! a[1;touch .git/x;b]", ">f if a[1;touch .git/x;b]", "x a[1;echo > .git/x;b]", "a[ # ]; touch .git/x",
        "A=1 a[ # ]; touch .git/x", "a[1;touch .git/x;b]",
    ]);
    fx.critical(&[
        "true; -p a[1;rm -rf /;b]", "-- a[1;rm -rf /;b]", "A=1 { a[1;rm -rf /;b]", "$x a[1;rm -rf /;b]", "'!' a[1;rm -rf /;b]", "a[ # ]; rm -rf /",
        "coproc X a[ # ]; rm -rf /", "a[1;rm -rf /;b]",
    ]);
    fx.ordinary(&["a[1;touch x;b]", "a[0 + 1]=1", "x a[1;rm -rf /srv/a/b;b]", "echo 'a[1;rm -rf /;b]'"]);
}

/// D-225 修正輪 4：先存放、之後才計算或執行的文字，不論在引號、here-doc 或反引號內。
#[test]
fn text_run_later_is_checked() {
    let fx = Fx::new();
    let stores = [
        "x='@'; ", "x=$(cat <<'E'\n@\nE\n); ", "x=${ cat <<'E'\n@\nE\n}; ", "read -r x <<< '@'; ", "read -r x < <(echo '@'); ", "mapfile -t x <<'E'\n@\nE\n",
        "cat >f <<'E'\n@\nE\nread x <f; ",
    ];
    let filled = |command: &str| -> Vec<String> {
        let math = stores.iter().flat_map(|s| [format!("a[$({command})]"), format!("a[`{command}`]")].map(|t| s.replace('@', &t) + "((x))"));
        let code = stores.iter().flat_map(|s| [command.to_string(), format!("`{command}`")].map(|t| s.replace('@', &t) + "eval \"$x\""));
        let direct = ["bash <<'E'\n@\nE", "bash -c '@'", "eval '@'", "source <(echo '@')", "trap '@' EXIT", "echo @ | bash"];
        math.chain(code).chain(direct.iter().map(|d| d.replace('@', command))).collect()
    };
    let refs = |list: &[String]| list.iter().map(|c| Box::leak(c.clone().into_boxed_str()) as &'static str).collect::<Vec<_>>();
    fx.protected(&refs(&filled("touch .git/x")));
    fx.critical(&refs(&filled("rm -rf /")));
    fx.protected(&[
        "cd .git; x='a[`touch x`]'; ((x)); cd ..", "(cd .git; eval 'touch x')", "(cd $D; eval 'touch x')", "x='a[`touch x`]'; (cd $D; ((x)))", "cd .git; eval \"touch x\"", "x='touch .git/x'; y=1; eval \"$x\"",
        "{touch,.git/x}", "env {touch,.git/x}",
    ]);
    fx.critical(&[
        "{rm,-rf,/}", "command {rm,-rf,/}", "{rm,-rf,/,{1..2}}", "x='rm -rf / \"'; eval \"$x\"", "D=/; x='a[$(rm -rf $D/*)]'; ((x))",
    ]);
    fx.ordinary(&[
        "x='a[`touch y`]'; ((x))", "x='rm -rf /'; echo \"$x\"", "cat <<'E'\nrm -rf /\n`rm -rf /`\nE", "i=1; ((i++)); echo 'rm -rf /'",
        "git commit -m \"don't rm it\"; eval \"$x\"", "eval \"$(ssh-agent -s)\"", "echo {1..300}", "bash x.sh 'rm -rf /'",
        "S=$(cd \"$(dirname \"$0\")\" && pwd); trap 'touch \"$T\"' EXIT", "S=$(cd $D && pwd); eval 'touch x'",
    ]);
}

#[test]
fn cd_changes_where_relative_paths_point() {
    let fx = Fx::new();
    fx.protected(&[
        "cd .git && touch x", "cd .git; echo > x", "pushd .git && touch x", "cd sub && touch ../.git/x", "cd -P .git && touch x",
        "cd .git/hooks && cd .. && touch x", "cd \"$D\" && touch x", "cd $(git rev-parse --show-toplevel) && echo > x",
        "command cd .git && touch x", "cd - && touch x", "CDPATH=/x; cd sub && touch x", "cd .git && cd - && cd .git && touch x",
    ]);
    fx.critical(&[
        "cd sub && rm -rf ../*", "cd sub/deep && rm -rf ../..", "cd .. && rm -rf *", "cd / && rm -rf *", "cd; rm -rf *", "cd ~ && rm -rf *",
        "cd $D && rm -rf x", "cd $D && rmdir x", "cd missing; rm -rf *", "cd missing || rm -rf *", "false && cd sub; rm -rf *",
        "(cd sub); rm -rf *", "cd sub | a; rm -rf *", "cd sub && a & rm -rf *", "if a; then cd sub; fi; rm -rf *",
        "if a; then cd sub; else rm -rf *; fi", "cd sub && cd - && rm -rf *", "pushd sub; popd; rm -rf *", "env cd sub; rm -rf *",
        "f() { cd sub; }; rm -rf *",
        // f-2：`cd` 之後的 `*` 一律算（D-193）
        "cd sub && rm -rf *", "cd sub; rm -rf *", "mkdir -p new && cd new && rm -rf *", "if a; then cd sub; rm -rf *; fi",
    ]);
    fx.ordinary(&[
        "cd sub && touch x", "cd $D && rm -rf /srv/a/b",
        "cd $D && echo > /srv/a/b", "cd sub && touch x; cd .. && touch y", "cd $D && cat x",
    ]);
}

#[test]
fn critical_paths_are_recognised() {
    let fx = Fx::new();
    fx.critical(&[
        "rm -rf /", "rm -rf /*", "rm -rf /etc", "rm -rf /usr/", "rm -rf /home/*", "rm -rf /tmp/../usr", "rmdir /opt", "rm -rf //",
        "rm -rf ~", "rm -rf ~/", "rm -rf ~/*", "rm -rf ~/.*", "rm -rf @/home", "rm -rf @/home/*",
        "rm -rf .", "rm -rf ./", "rm -rf ..", "rm -rf @/home/proj", "rm -rf '@/home/proj'", "rm -rf *", "rm *", "rm -rf ./*",
        "rm -rf .*", "rm -rf .??*", "rm -rf .[!.]*", "rm -rf */", "rm -rf @", "rm -rf @/*", "rm -rf sub/../*", "rm -rf sub/..",
        "rm -rf ../pro*", "rm -rf ../../ho?e", "rm -rf /[e]tc", "rm -rf {*,.*}", "rm -rf ../{proj,x}", "rm -rf sub -- .",
        "/bin/rm -rf .", "\\rm -rf .", "rm -rf s*/..", "rm -rf ../PROJ",
    ]);
    fx.ordinary(&[
        "rm *.log", "rm -rf sub/*", "rm -rf sub/deep", "rm -rf '*'", "rm -rf \"./*\"", "rm -rf ../other", "rm -rf ../oth*",
        "rm -rf .eslint*", "rm -rf build dist", "rm -rf /srv/a/b", "rm -rf {a,b}", "rm", "rm -rf", "ls /", "mv x /",
    ]);
}

/// 目標含展開時以看得到的文字比對；`rm`、`rmdir` 另見 `removals`。
#[test]
fn unknown_targets() {
    let fx = Fx::new();
    fx.protected(&["touch $D/.git/x", "echo > \"$HOME/.bashrc\"", "touch .git/$D", "cd .git && touch \"$D\"", "cp a $D/.npmrc", "touch ~root/.bashrc"]);
    fx.ordinary(&["touch $D", "echo > $D/x", "echo > \"$D\"", "cp $D/.git/config x", "echo '$D'", "rm -rf '$D'"]);
}

#[test]
fn unparseable_commands_with_rm_are_critical() {
    let fx = Fx::new();
    fx.critical(&["rm -rf 'x", "a; /bin/rm x $(", "rmdir \"x", "echo $((1)); (rm x"]);
    fx.protected(&["touch .git/x; echo 'x"]);
    fx.ordinary(&["echo 'x", "echo \"perform", "alarm 'x"]);
}

/// 根目錄為 cwd、沒有家目錄等邊界。
#[test]
fn unusual_environment() {
    let hit = |c: &str, cwd: &str| check("bash", &json!({ "command": c }), Path::new(cwd), None, &Session::default());
    assert!(matches!(hit("rm -rf *", "/"), Some(Hit::CriticalRemoval(_))));
    assert!(matches!(hit("rm -rf ~/x", "/srv/a/b"), Some(Hit::CriticalRemoval(_))));
    assert!(matches!(hit("cd && rm -rf x", "/srv/a/b"), Some(Hit::CriticalRemoval(_))));
    assert_eq!(hit("rm -rf x", "/srv/a/b"), None);
}

/// D-225 修正輪 5：分不清楚 `${…}` 的結尾時，後面的命令仍要判定；`$'…'` 寫成的名稱與路徑也是。
#[test]
fn commands_after_ambiguous_quotes_are_checked() {
    let fx = Fx::new();
    let wrap = |command: &str| {
        [
            format!("echo \"${{HOME:-'\"'}}\"; {command}; echo \"'\"'}}\" # '"),
            format!("echo \"${{NOPE:='\"'}}\"; {command}; echo \"'\"'}}\" # '"),
            format!("echo \"${{HOME#'\"'}}\"; {command}; echo \"'\"'}}\" # '"),
            format!("echo \"${{HOME/'\"'/x}}\"; {command}; echo \"'\"'/x}}\" # '"),
            format!("echo \"${{NOPE:-'}}'}}\"; {command}; echo \"'}}\" # '"),
            format!("cat <<E\n${{NOPE:-'\"'}}\nE\n{command}\ncat <<E\n'\"'}}\nE"),
            format!("echo \"${{NOPE:-'$({command})'}}\""),
        ]
    };
    for command in ["touch .git/x", "echo x > .git/x", "touch $'.git/x'", "echo x > $'.git/x'", "$'touch' .git/x"] {
        fx.protected(&wrap(command).each_ref().map(String::as_str));
        fx.protected(&[command]);
    }
    for command in ["rm -rf /", "$'rm' -rf /", "$'sudo' $'r\\x6d' -rf /"] {
        fx.critical(&wrap(command).each_ref().map(String::as_str));
        fx.critical(&[command]);
    }
    fx.ordinary(&["echo \"${X:-it's}\"; touch a", "echo \"${X%.*}\" > out", "touch $'a'", "D=$'a' touch b", "echo \"${X:-'\"'}\"; touch a"]);
}
