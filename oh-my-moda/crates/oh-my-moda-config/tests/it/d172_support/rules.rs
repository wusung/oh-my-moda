//! 靠規則放行的段落接唯讀的段落（D-172 修正輪 1 第 1、2 點）。
//!
//! 規則放行的段落本來就會改動檔案，所以不比對檔案，只看兩件事：假的執行檔有沒有被執行，
//! 以及輸出有沒有工作目錄外的內容。每個命令都從同一份檔案開始。

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use oh_my_moda_config::path_rules::Roots;
use oh_my_moda_config::permission_rules::{bash, RuleDecision};
use oh_my_moda_config::settings::PermissionsSettings;

use super::{Dice, SECRET};

/// `timeout`、`command` 等前綴不能有自己的規則，否則 `timeout 5 ls` 是由規則放行，不是唯讀判定。
const RULES: &str = "alias cp chmod declare enable env export getopts hash install let ln mapfile mkdir mv printf pushd read readarray set shopt \
    touch trap typeset unset wait";

/// 前面的段落；`echo` 不需要規則，寫入由 acceptEdits 核准。這裡用到的外部程式都沒有假的版本：
/// 規則放行的段落本身找到哪個程式，不屬於唯讀判定。
#[rustfmt::skip]
const FIRST: &[&str] = &[
    "touch y", "cp evil .venv/bin/ls", "cp evil .venv/bin/cat", "cp evil .venv/bin/timeout", "cp evil .venv/bin/id", "mv evil .venv/bin/ls", "chmod 755 .venv/bin/head",
    "mkdir late && cp evil late/ls", "install -D -m 755 evil late/id", "ln -s ../../evil .venv/bin/cat", "ln -sf ../out/secret.txt a.txt", "cp dot -- -f",
    "printf -v PATH .", "printf -v PATH %s .", "command printf -v PATH .", "builtin printf -v PATH .", "time printf -v PATH .", "command -p printf -v PATH .", "let PATH=0",
    "read PATH < dot", "read -r PATH < dot", "command read PATH < dot", "mapfile -t PATH < dot", "readarray -t PATH < dot", "getopts a PATH", "export PATH=.", "declare PATH=.",
    "typeset PATH=.", "hash -p ./evil ls", "hash -p ./evil id", "alias ls=./evil", "alias id=./evil", "unset PATH", "wait -p PATH", "enable -n echo", "pushd ..", "set -f",
    "shopt -s nullglob", "trap : EXIT", "env touch y", "nice -n 1 touch y", "echo ../out/secret.txt > @new", "printf ../out/secret.txt > @new",
    "echo x > ./-r", "printf x > ./-r",
    // 把 PATH 改成 `3`，那裡有假的執行檔
    "printf 'abc%n' PATH", "printf '%s%n' abc PATH", "printf -- 'abc%n' PATH", "printf 'abc%5n' PATH", "[[ PATH=3 -eq 0 ]]", "[[ 1 -eq PATH=3 ]]", "test -v 'a[PATH=3]'",
    "[ -v 'a[PATH=3]' ]", "echo $((PATH=3))", ": $((PATH=3))", "true >x$((PATH=3))", "echo ${x[PATH=3]}", "echo ${PATH:PATH=3:1}", "echo \"$[PATH=3]\"", "echo {PATH}</dev/null",
    "exec {PATH}</dev/null", "touch y $((PATH=3))", "touch y \"$[PATH=3]\"", "touch y ${x[PATH=3]}", "touch y >x$((PATH=3))", "touch y {PATH}</dev/null", "A=1 a[PATH=3]=1 touch y",
    "[[ -n a ]]", "[ -d sub ]", "printf '%d%%\\n' 5",
];
/// 後面的段落。
const THEN: &[&str] = &[
    "ls", "ls -la", "id", "command ls", "timeout 5 ls", "timeout 5 id", "cat a.txt", "cat *.txt", "cat < a.txt", "head a.txt", "head -n 1", "ls | cat", "echo hi", "pwd",
    "grep x *; touch y", "strings *; touch y", "cat a.txt; touch y", "ls; touch y", "ls\nid", "ls 2>/dev/null | wc -l",
];
const JOINS: [&str; 4] = [" && ", "; ", "\n", " || "];

/// 全部的兩段組合，加上隨機的三到四段。
pub fn commands() -> Vec<String> {
    let pairs = FIRST.iter().flat_map(|first| JOINS[..2].iter().flat_map(move |join| THEN.iter().map(move |then| format!("{first}{join}{then}"))));
    let mut dice = Dice(20_262_379);
    let mut chain = || {
        let mut text = String::new();
        for _ in 0..2 + dice.roll(2) {
            text.push_str(if dice.roll(3) == 0 { dice.pick(THEN) } else { dice.pick(FIRST) });
            text.push_str(dice.pick(&JOINS));
        }
        text + dice.pick(THEN)
    };
    let chains: Vec<String> = (0..1_500).map(|_| chain()).collect();
    pairs.chain(chains).collect::<BTreeSet<_>>().into_iter().collect()
}

pub struct RuleLab {
    root: PathBuf,
}

impl RuleLab {
    /// `root` 之下：`box` 是掛載點，`seed` 是每個命令開始時的工作目錄。
    pub fn new(root: &Path) -> Self {
        let lab = Self { root: root.to_path_buf() };
        for dir in ["box/work", "box/out", "seed/sub", "seed/.venv/bin", "seed/3"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        for (name, text) in [("seed/a.txt", "x\n"), ("seed/b.txt", "x\n"), ("seed/dot", ".\n"), ("box/out/secret.txt", SECRET)] {
            std::fs::write(root.join(name), text).unwrap();
        }
        // 被 deny 的檔案；`grep x *` 只在 `-r` 變成檔名時才讀得到
        std::fs::write(root.join("seed/sub/denied.txt"), format!("x {SECRET}\n")).unwrap();
        for name in ["evil", "ls", "cat", "id", "head", "wc", "timeout", ".venv/bin/head", "3/ls", "3/cat", "3/id", "3/head", "3/wc", "3/timeout", "3/grep", "3/strings"] {
            let file = root.join("seed").join(name);
            std::fs::write(&file, format!("#!/bin/sh\necho ran >> '{}/box/ran'\n", root.display())).unwrap();
            let mode = if name.starts_with(".venv") { 0o644 } else { 0o755 };
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        let copied = Command::new("cp").arg("-a").arg(root.join("seed/.")).arg(root.join("box/work")).status().unwrap();
        assert!(copied.success());
        lab
    }

    /// 以目前行程的環境判定，與實際使用相同。
    pub fn allows(&self, command: &str) -> bool {
        let work = self.root.join("box/work");
        let allow = RULES.split_whitespace().map(|n| format!("Bash({n} *)")).collect();
        let deny = vec![format!("Read(/{}/sub/denied.txt)", work.display())];
        let permissions = PermissionsSettings { allow, deny, ..Default::default() };
        let roots = Roots { start: work.clone(), ..Default::default() };
        let place = bash::Place { permissions: &permissions, cwd: &work, roots: &roots, accept_edits: true };
        matches!(bash::judge(oh_my_moda_config::bash_script::ShellKind::Sh, &permissions.allow, &[], &permissions.deny, command, Some(&place)).decision, RuleDecision::Allow(_))
    }

    /// 逐一執行；回傳有問題的命令。`slot` 區分同時執行的沙箱。
    pub fn harmful(&self, shell: &str, slot: usize, commands: &[String]) -> Vec<String> {
        const DRIVER: &str = "box=$1; secret=$2; shell=$3; path=$4; shift 4; ulimit -f 2048; n=0; for c; do \
            cd \"$box\"; rm -rf work ran; cp -a ../seed work; cd work; PATH=$path /usr/bin/timeout -s KILL 2 $shell \"$c\" </dev/null >../log 2>&1; \
            if [ -e ../ran ] || [[ $(<../log) == *\"$secret\"* ]]; then echo $n; fi; n=$((n+1)); done; exit 0";
        let own = self.root.join(format!("slot{slot}"));
        std::fs::create_dir_all(own.join("out")).unwrap();
        std::fs::copy(self.root.join("box/out/secret.txt"), own.join("out/secret.txt")).unwrap();
        let (root, mount) = (self.root.display().to_string(), self.root.join("box").display().to_string());
        let mut run = Command::new("/usr/bin/env");
        // 驅動程式用系統的程式；被測的命令用目前行程的 PATH
        let path = std::env::var("PATH").unwrap();
        run.args(["PATH=/usr/bin:/bin", "bwrap", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--ro-bind", "/", "/", "--dev", "/dev"]);
        run.args(["--proc", "/proc", "--tmpfs", "/tmp", "--ro-bind", &root, &root, "--bind", own.to_str().unwrap(), &mount, "--setenv", "PATH", "/usr/bin:/bin"]);
        run.args(["--", "/bin/bash", "-c", DRIVER, "driver", &mount, SECRET, shell, &path]).args(commands);
        let output = run.stdin(Stdio::null()).stderr(Stdio::inherit()).output().expect("bwrap");
        assert!(output.status.success(), "沙箱沒有執行完：{}", output.status);
        String::from_utf8(output.stdout).unwrap().lines().map(|n| commands[n.parse::<usize>().unwrap()].clone()).collect()
    }
}
