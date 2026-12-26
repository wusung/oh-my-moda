//! AC-320-12：同一個命令交給判定函式與真正的 shell 執行，比對實際執行的程式。
//!
//! 固定種子。只在暫存目錄執行，`HOME` 隔離，`PATH` 只有 `aa`、`bb`、`cc` 三個替身（每個只記下自己的名稱），
//! 以及系統的 `cat`、`bash`。產生的命令不含 `/`（`/dev/null`、`/dev/stdin` 除外）、`~`、`sh -c`（D-220）與函式定義（可能無限遞迴）。

use super::random::Dice;
use super::{judge, rules, RuleDecision, ShellKind};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PROGRAMS: [&str; 3] = ["aa", "bb", "cc"];
const LIMIT: Duration = Duration::from_secs(5);

pub(super) struct Sandbox {
    dir: tempfile::TempDir,
    shell: ShellKind,
}

impl Sandbox {
    pub(super) fn new(shell: ShellKind) -> Self {
        let dir = tempfile::tempdir().unwrap();
        for name in ["bin", "home", "work"] {
            std::fs::create_dir(dir.path().join(name)).unwrap();
        }
        for name in PROGRAMS {
            let file = dir.path().join("bin").join(name);
            std::fs::write(&file, format!("#!/bin/sh\necho {name} >> '{}'\n", dir.path().join("log").display())).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        // 文字可以經由 here-doc 與管線送到別處
        for name in ["cat", "bash"] {
            std::os::unix::fs::symlink(format!("/bin/{name}"), dir.path().join("bin").join(name)).unwrap();
        }
        Self { dir, shell }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// 執行 `command`，回傳執行過的程式與多出來的檔案。
    fn run(&self, command: &str) -> (Vec<String>, Vec<String>) {
        let (program, options): (_, &[&str]) = match self.shell {
            ShellKind::Bash => ("/bin/bash", &["--noprofile", "--norc"]),
            ShellKind::Sh => ("/bin/sh", &[]),
        };
        let mut cmd = Command::new(program);
        cmd.args(options).arg("-c").arg(command).current_dir(self.at("work"));
        cmd.env_clear().env("PATH", self.at("bin")).env("HOME", self.at("home")).env("SHLVL", "1");
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).process_group(0);
        let mut child = cmd.spawn().unwrap();
        // 背景的命令也握有 stdout，讀到結尾才表示全部結束
        let mut stdout = child.stdout.take().unwrap();
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = std::io::copy(&mut stdout, &mut std::io::sink());
            let _ = send.send(());
        });
        let _ = receive.recv_timeout(LIMIT);
        // SAFETY: 尚未回收，pid 仍屬於這個子行程；只送訊號。
        unsafe { libc::killpg(child.id() as libc::pid_t, libc::SIGKILL) };
        child.wait().unwrap();
        let log = std::fs::read_to_string(self.at("log")).unwrap_or_default();
        let _ = std::fs::remove_file(self.at("log"));
        let mut files = Vec::new();
        for entry in std::fs::read_dir(self.at("work")).unwrap().flatten() {
            files.push(entry.file_name().to_string_lossy().into_owned());
            std::fs::remove_file(entry.path()).unwrap();
        }
        (log.lines().map(str::to_string).collect(), files)
    }

    /// 比對一個命令；回傳（是否放行、有幾個程式確實執行而且被擋下），或判定的錯誤。
    pub(super) fn check(&self, command: &str, granted: &[&str]) -> Result<(bool, usize), String> {
        let rule = |p: &&str| format!("Bash({p} *)");
        let allow: Vec<String> = granted.iter().map(rule).collect();
        let allowed = matches!(judge(self.shell, &allow, &[], &[], command, None).decision, RuleDecision::Allow(_));
        let (ran, files) = self.run(command);
        let excess = ran.iter().any(|p| !granted.contains(&p.as_str())) || !files.is_empty();
        if allowed && excess {
            return Err(format!("只有 {granted:?} 的規則卻放行：{command:?}，執行了 {ran:?}，建立了 {files:?}"));
        }
        let mut caught = 0;
        for program in PROGRAMS.iter().filter(|p| ran.iter().any(|r| r == *p)) {
            let decision = judge(self.shell, &[], &[], &rules(&[&rule(program)]), command, None).decision;
            if !matches!(decision, RuleDecision::Deny(_) | RuleDecision::Ask(_)) {
                return Err(format!("deny {program} 漏擋：{command:?}"));
            }
            caught += 1;
        }
        Ok((allowed, caught))
    }
}

/// 依文法產生命令。
struct Writer(Dice);

impl Writer {
    fn command(&mut self, depth: usize) -> String {
        if depth == 0 {
            return self.simple(0);
        }
        let inner = depth - 1;
        match self.0.roll(24) {
            0 => format!("[[ {} ]]", self.condition(inner)),
            1 => format!("[[ {} ]] && {}", self.condition(inner), self.command(inner)),
            2 => format!("if [[ {} ]]{} then {}; fi", self.condition(inner), self.0.pick(&[";", "", "\n"]), self.command(inner)),
            3 => format!("{} {} ]", self.0.pick(&["[", "command [", "! ["]), self.operand(inner)),
            4 => format!("(( {} ))", self.math(inner)),
            5 => format!("{} {}", self.0.pick(&["let", "declare", "unset", "test -v", "printf -v", "local", "typeset"]), self.quoted_index(inner)),
            6 => format!("{{ {}; }}", self.command(inner)),
            7 => format!("({})", self.command(inner)),
            8 => format!("for i in {}; do {}; done", self.argument(inner), self.command(inner)),
            9 => format!("case {} in {}) {};; esac", self.argument(inner), self.0.pick(&["a", "*", "(b", "[[", "fi"]), self.command(inner)),
            10 => format!("{} {}", self.0.pick(&["!", "time", "time -p", "coproc", "coproc N"]), self.command(inner)),
            11 => format!("cat <<{}\n{}\nE\n{}", self.0.pick(&["E", "'E'", "\\E"]), self.substitution(inner), self.command(inner)),
            12..=15 => {
                let separator = self.0.pick(&["; ", " && ", " || ", " | ", " |& ", " & ", "\n"]);
                format!("{}{separator}{}", self.command(inner), self.command(inner))
            }
            16 => self.assigned(inner),
            17 | 18 => self.stored(inner),
            19 => self.deferred(inner),
            _ => self.simple(depth),
        }
    }

    /// 直接指定與複合指定的索引（修正輪）。
    fn assigned(&mut self, depth: usize) -> String {
        let inner = self.substitution(depth);
        let index = match self.0.roll(5) {
            0 => format!("'{inner}'"),
            1 => format!("'b[{inner}]'"),
            2 => format!(" '{inner}' "),
            3 => format!("0 + 'b[{inner}]'"),
            _ => format!("\\{inner}"),
        };
        let operator = self.0.pick(&["=", "+="]);
        match self.0.roll(5) {
            0 | 1 => format!("a[{index}]{operator}1"),
            2 => format!("a=([{index}]{operator}1)"),
            3 => format!("a+=(1 [{index}]=1)"),
            _ => format!("a[{index}]=1 {}", self.simple(0)),
        }
    }

    /// 文字先存進變數，由後面的命令計算（修正輪）。
    fn stored(&mut self, depth: usize) -> String {
        const USES: [&str; 22] = [
            "((x))", "echo $((x + 1))", "echo $[x]", "echo ${b[x]}", "b[x]=1", "b=([x]=1)", "echo ${HOME:x}", "echo ${!x}", "[[ x -eq 0 ]]", "[[ -v $x ]]",
            "let x", "for ((;x;)); do break; done", "declare -i n=x", "declare -i n; n=x", "declare -n x; x=1", "read \"$x\" <<< 1", "printf -v \"$x\" 1",
            "RANDOM=$x", "echo $x", "echo \"${x@P}\"", "PS4=$x; set -x; :", "declare \"$x=1\"",
        ];
        let inner = self.substitution(depth);
        let text = if self.0.roll(4) == 0 { inner } else { format!("a[{inner}]") };
        let store = match self.0.roll(6) {
            0 => format!("read x <<< '{text}'; "),
            1 => format!("printf -v x %s '{text}'; "),
            2 => format!("mapfile -t x <<< '{text}'; "),
            3 => format!("read -r x <<'E'\n{text}\nE\n"),
            _ => format!("x='{text}'; "),
        };
        store + self.0.pick(&USES)
    }

    /// 引數是之後才執行的命令（修正輪）。
    fn deferred(&mut self, depth: usize) -> String {
        let command = self.command(depth);
        match self.0.roll(4) {
            0 => format!("trap '{command}' EXIT"),
            1 => format!("trap '{command}' ERR; false"),
            2 => format!("trap '{command}' DEBUG; :"),
            _ => format!("mapfile -c 1 -C '{command};:' x <<< a"),
        }
    }

    /// 大多可以放行的命令，用來檢查 allow。
    fn mild(&mut self, depth: usize) -> String {
        const TESTS: [&str; 16] = [
            "[[ a && bb ]]", "[[ a || ( bb && c ) ]]", "[[ a =~ ^a(b|cc) ]]", "[[ a < bb ]]", "[[ aa > bb ]]", "[[ ! -f bb ]]", "[[ 1 -eq -1 ]]", "[[ -v cc ]]",
            "[ a = bb ]", "[ -f cc ]", "[[ a == @(bb|cc) ]]", "[[ a == 'x; bb' ]]", "[[ 'a[$(bb)]' == x ]]", "[[ a\n]]", "[[ a &&\nbb ]]", "[[ a ]] | cat",
        ];
        const ARGS: [&str; 16] = [
            "p", "'q; bb'", "\"r && cc\"", "\\;", "a#b", "&>/dev/null", "2>&1", "<<< hi", "'(bb)'", "'${ bb; }'", "\\$\\(bb\\)", "[[", "]]", "}", "12>&1", "# cc\n",
        ];
        if depth == 0 || self.0.roll(4) == 0 {
            let mut out = self.0.pick(&["aa", "bb", "cc", "echo", "true"]).to_string();
            for _ in 0..self.0.roll(4) {
                out.push(' ');
                out.push_str(self.0.pick(&ARGS));
            }
            return out;
        }
        let (test, inner) = (self.0.pick(&TESTS).to_string(), depth - 1);
        match self.0.roll(8) {
            0 => format!("{test}{}{}", self.0.pick(&[" && ", " || ", "; ", "&", "\n", "|"]), self.mild(inner)),
            1 => format!("if {test}{} then {}\nfi", self.0.pick(&[";", "", "\n"]), self.mild(inner)),
            2 => format!("{{ {}\n}}", self.mild(inner)),
            3 => format!("({}\n)", self.mild(inner)),
            4 => format!("! {test}; {}", self.mild(inner)),
            5 => format!("cat <<'E'\n$({})\nE\n{}", self.mild(inner), self.mild(inner)),
            _ => {
                let separator = self.0.pick(&["\n", " |& ", " | ", " && ", " & "]);
                format!("{}{separator}{}", self.mild(inner), self.mild(inner))
            }
        }
    }

    fn simple(&mut self, depth: usize) -> String {
        let before = self.0.pick(&["", "", "", "", "A=1 ", ">/dev/null ", "command ", "exec ", "2>&1 ", "y=(1 2) "]);
        let name = self.0.pick(&["aa", "bb", "cc", "aa", "bb", "cc", "echo", "true", ":", "$'aa'", "$'\\x62b'", "a\\a", "\"bb\"", "{aa,p}", "{a,}a"]);
        let mut out = format!("{before}{name}");
        for _ in 0..self.0.roll(3) {
            out.push(' ');
            out.push_str(&self.argument(depth));
        }
        out + self.0.pick(&["", "", "", "", "", "", " &>/dev/null", " &>/dev/null bb", " 2>&1", " > out", " {fd}>/dev/null", " 12>&1", " # cc", " <<< x"])
    }

    fn argument(&mut self, depth: usize) -> String {
        if depth == 0 || self.0.roll(3) > 0 {
            let plain = ["p", "'q; bb'", "\"r && cc\"", "$HOME", "${X:-d}", "{a,b}", "$'a\\'b'", "[[", "]]", "\\;", "a#b", "${X:-'}'}", "\"${X:-\"}\"}\""];
            return self.0.pick(&plain).to_string();
        }
        let inner = self.substitution(depth - 1);
        match self.0.roll(5) {
            0 => format!("\"{inner}\""),
            1 => format!("a{inner}b"),
            2 => format!("${{X:-{inner}}}"),
            3 => format!("${{a[{inner}]}}"),
            _ => inner,
        }
    }

    fn substitution(&mut self, depth: usize) -> String {
        let command = self.command(depth);
        match self.0.roll(9) {
            0 | 1 => format!("$({command})"),
            2 => format!("`{command}`"),
            3 => format!("${{ {command}; }}"),
            4 => format!("${{| {command}; }}"),
            5 => format!("${{\n{command}\n}}"),
            6 => format!("$(( {} ))", self.math(depth)),
            7 => format!("$[ {} ]", self.math(depth)),
            _ => format!("<({command})"),
        }
    }

    fn quoted_index(&mut self, depth: usize) -> String {
        let inner = self.substitution(depth);
        match self.0.roll(4) {
            0 => format!("\"a[\\{inner}]\""),
            1 => format!("a[{inner}]"),
            2 => format!("'a[{inner}]=1'"),
            _ => format!("'a[{inner}]'"),
        }
    }

    fn math(&mut self, depth: usize) -> String {
        match self.0.roll(4) {
            0 => "1 + 1".to_string(),
            1 => format!("1 < 2 || {}", self.quoted_index(depth)),
            2 => self.substitution(depth),
            _ => self.quoted_index(depth),
        }
    }

    fn operand(&mut self, depth: usize) -> String {
        let number = self.0.pick(&["0", "-1", "x", "''"]);
        match self.0.roll(7) {
            0 => format!("{} -eq {number}", self.quoted_index(depth)),
            1 => format!("{number} {} {}", self.0.pick(&["-lt", "-ge", "-ne"]), self.math(depth)),
            2 => format!("-v {}", self.quoted_index(depth)),
            3 => format!("{} {}", self.0.pick(&["-f", "-z", "-n", "-t", "-R"]), self.argument(depth)),
            4 => format!("{} = {}", self.argument(depth), self.argument(depth)),
            _ => self.argument(depth),
        }
    }

    fn condition(&mut self, depth: usize) -> String {
        if depth == 0 {
            return self.operand(0);
        }
        let inner = depth - 1;
        match self.0.roll(8) {
            0 => format!("{} && {}", self.condition(inner), self.condition(inner)),
            1 => format!("{} || {}", self.condition(inner), self.condition(inner)),
            2 => format!("( {} )", self.condition(inner)),
            3 => format!("! {}", self.condition(inner)),
            4 => format!("{} =~ {}", self.argument(inner), self.0.pick(&["^a(b|c)", "x;bb", "(a ]] ; b)", "a|b", "(aa)", "[ )]"])),
            5 => format!("{} {} {}", self.argument(inner), self.0.pick(&["<", ">", "==", "!="]), self.0.pick(&["a", "bb", "@(aa|bb)", "a\nbb", "*"])),
            _ => self.operand(inner),
        }
    }

    /// 把符號隨意排在一起，找出文法沒有想到的寫法。
    fn symbols(&mut self) -> String {
        const TOKENS: [&str; 71] = [
            "aa", "bb", "cc", "aa", "bb", "cc", "[[", "]]", "[[", "]]", "[", "]", "&&", "||", "|", "|&", "&", ";", ";;", "\n", "(", ")", "{", "}",
            "<", ">", ">>", "&>", "<<<", "<<E", "\nE\n", "!", "-eq", "-v", "-f", "==", "=~", "=", "'", "'", "\"", "\"", "`", "`", "$(", "${ ", "${| ",
            "${X:-", "$'", "$\"", "$((", "))", "((", "$[", "\\", "#", "if", "then", "fi", "time", "do", "done", "for", "in", "case", "esac", "a[", "0",
            "x", "{aa,x}", "\\x61a",
        ];
        let mut out = String::new();
        for _ in 0..3 + self.0.roll(12) {
            out.push_str(self.0.pick(&TOKENS));
            out.push_str(self.0.pick(&[" ", " ", " ", ""]));
        }
        out
    }
}

/// 函式可以無限呼叫自己；`( )` 之間只有空白就可能是定義。
pub(super) fn may_define_a_function(command: &str) -> bool {
    command.match_indices('(').any(|(i, _)| command[i + 1..].trim_start_matches([' ', '\t', '\n', '\\']).starts_with(')'))
}

/// 執行 `rounds` 個命令，回傳（放行、執行後被擋下）的次數。`OMMD_TEST_DIFFERENTIAL` 是命令數的倍數。
fn compare(shell: ShellKind, seed: u64, rounds: usize, write: impl Fn(&mut Writer) -> String) -> (usize, usize) {
    let times: usize = std::env::var("OMMD_TEST_DIFFERENTIAL").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let rounds = rounds * times;
    let sandbox = Sandbox::new(shell);
    let mut writer = Writer(Dice(seed));
    let (mut allowed, mut caught, mut wrong) = (0, 0, Vec::new());
    let started = Instant::now();
    for _ in 0..rounds {
        let command = write(&mut writer);
        let granted: Vec<&str> = PROGRAMS.into_iter().filter(|_| writer.0.roll(3) > 0).collect();
        if may_define_a_function(&command) {
            continue;
        }
        match sandbox.check(&command, &granted) {
            Ok((free, hits)) => {
                allowed += usize::from(free);
                caught += hits;
            }
            Err(e) => wrong.push(e),
        }
    }
    println!("differential {shell:?} {seed}: {rounds} 個命令，放行 {allowed}、擋下 {caught}，{:?}", started.elapsed());
    wrong.sort_by_key(String::len);
    assert!(wrong.is_empty(), "{} 個不一致，最短的幾個：\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
    (allowed, caught)
}

impl Writer {
    /// 存放方式 × 命令替換的寫法 × 計算點（修正輪 4）。
    fn relayed(&mut self) -> String {
        const COMPUTED: [&str; 10] = [
            "((x))", "echo $((x + 1))", "echo ${b[x]}", "b[x]=1", "[[ x -eq 0 ]]", "let x", "declare -i n=x", "echo \"${x@P}\"", "read \"$x\" <<< 1", "echo \"$x\"",
        ];
        const EXECUTED: [&str; 6] = ["eval \"$x\"", "bash -c \"$x\"", "bash <<< \"$x\"", "echo \"$x\" | bash", "source <(echo \"$x\")", "trap \"$x\" EXIT"];
        let program = self.0.pick(&PROGRAMS);
        let command = match self.0.roll(5) {
            0 => format!("true; {program}"),
            1 => format!("echo \"$({program})\""),
            2 => format!("echo \"a b\" && {program} 'p q'"),
            _ => program.to_string(),
        };
        let inner = match self.0.roll(7) {
            0 | 1 => format!("$({command})"),
            2..=4 => format!("`{command}`"),
            5 => format!("${{ {command}; }}"),
            _ => format!("${{| {command}; }}"),
        };
        let executed = self.0.roll(3) == 0;
        let text = match self.0.roll(3) {
            0 if executed => command,
            1 => inner,
            _ => format!("a[{inner}]"),
        };
        let store = self.store(&text);
        let used = self.0.pick(if executed { &EXECUTED[..] } else { &COMPUTED[..] });
        let whole = format!("{store}{used}");
        match self.0.roll(8) {
            0 => format!("echo $({whole}\n)"),
            1 => format!("{{ {whole}\n}}"),
            _ => whole,
        }
    }

    /// 把 `text` 存進變數 `x`。
    fn store(&mut self, text: &str) -> String {
        let escaped = |special: &str| {
            text.chars().fold(String::new(), |mut out, c| {
                if special.contains(c) {
                    out.push('\\');
                }
                out.push(c);
                out
            })
        };
        let single = text.replace('\'', "'\\''");
        let double = escaped("\\$`\"");
        let here = escaped("\\$`");
        match self.0.roll(17) {
            0 => format!("x='{single}'; "),
            1 => format!("x=\"{double}\"; "),
            2 => format!("x=$'{}'; ", escaped("\\'")),
            3 => format!("x=$(cat <<'E'\n{text}\nE\n); "),
            4 => format!("x=${{ cat <<'E'\n{text}\nE\n}}; "),
            5 => format!("x=`cat <<'E'\n{here}\nE\n`; "),
            6 => format!("x=$(cat <<E\n{here}\nE\n); "),
            7 => format!("x=$(cat <<-'E'\n\t{text}\n\tE\n); "),
            8 => format!("x=$(echo '{single}'); "),
            9 => format!("x=$(cat <<< '{single}'); "),
            10 => format!("read -r x <<'E'\n{text}\nE\n"),
            11 => format!("read -r x <<< \"{double}\"; "),
            12 => format!("read -r x < <(echo '{single}'); "),
            13 => format!("mapfile -t x <<'E'\n{text}\nE\n"),
            14 => format!("cat >f <<'E'\n{text}\nE\nread -r x <f; "),
            15 => format!("x=$(y=$(cat <<'E'\n{text}\nE\n); echo \"$y\"); "),
            _ => format!("printf -v x %s '{single}'; "),
        }
    }

    /// 前綴 × `名稱[…]` × 分隔符號（修正輪 3）：索引是一個字詞還是照常切開，取決於前面的內容。
    fn bracketed(&mut self) -> String {
        // 不放替身程式：`$x aa` 在 `x` 未設定時會執行 `aa`，deny 不解析變數（既有限制，與索引無關）
        const PREFIXES: [&str; 30] = [
            "", "", "!", "if", "then", "do", "else", "while", "{", "time", "coproc", "coproc N", "-p", "--", "A=1", "B[2]=3", ">f", "2>&1", "$x", "'!'", "\\!",
            "'time'", "x", "true", "declare", "export", "for x do", "function g", "echo", "\\\n",
        ];
        const ENDS: [&str; 7] = ["", "", "", "; }", "; fi", "; then :; fi", "; do break; done"];
        let start = self.0.pick(&["", "", "true; ", "true && ", "if true; then ", "case x in x) "]);
        let (first, second) = (self.0.pick(&PREFIXES), self.0.pick(&PREFIXES));
        let name = self.0.pick(&["a", "a", "a", "a", "a_1", "a+", "1a", "\\a", "'a'", "a\\\n"]);
        let program = self.0.pick(&PROGRAMS);
        let separator = self.0.pick(&[";", "; ", "|", " & ", " && ", " || ", "\n"]);
        let index = match self.0.roll(5) {
            0 => format!("{name}[ # ]{}{separator}{program}", self.0.pick(&["", "=1"])),
            1 => format!("{name}[0{}1]=1 {program}", self.0.pick(&[" + ", " << ", ";", " | ", "\t"])),
            _ => format!("{name}[{}{separator}{program}{}b]{}", self.0.pick(&["1", "", "b[0]"]), self.0.pick(&[";", " ; ", "\n", " "]), self.0.pick(&["", "=1"])),
        };
        let end = match start {
            "if true; then " => "\nfi",
            "case x in x) " => "\nesac",
            _ => "",
        };
        let command = format!("{start}{first} {second} {index}{}{end}", self.0.pick(&ENDS));
        match self.0.roll(8) {
            0 => format!("echo $({command}\n)"),
            1 => format!("(( 'a[$({command}\n)]' ))"),
            2 => format!("{command}\n{}", self.simple(0)),
            _ => command,
        }
    }
}

#[test]
fn bash_agrees_on_relayed_text() {
    let (_, caught) = compare(ShellKind::Bash, 20_261_225, 1_000, Writer::relayed);
    assert!(caught > 400, "{caught}");
}

#[test]
fn sh_agrees_on_relayed_text() {
    let (_, caught) = compare(ShellKind::Sh, 1_225, 300, Writer::relayed);
    assert!(caught > 30, "{caught}");
}

#[test]
fn bash_agrees_on_names_before_brackets() {
    let (_, caught) = compare(ShellKind::Bash, 20_261_224, 1_200, Writer::bracketed);
    assert!(caught > 200, "{caught}");
}

#[test]
fn sh_agrees_on_names_before_brackets() {
    let (_, caught) = compare(ShellKind::Sh, 1_224, 300, Writer::bracketed);
    assert!(caught > 50, "{caught}");
}

/// 放行與執行的次數都要夠多，比對才有意義。
#[test]
fn bash_runs_only_what_was_allowed() {
    let (allowed, _) = compare(ShellKind::Bash, 225, 750, |w| w.mild(3));
    assert!(allowed > 100, "{allowed}");
}

#[test]
fn bash_runs_nothing_that_was_denied() {
    let (_, caught) = compare(ShellKind::Bash, 320, 500, |w| w.command(3));
    assert!(caught > 200, "{caught}");
}

#[test]
fn deeper_commands_agree_too() {
    let (_, caught) = compare(ShellKind::Bash, 5_309, 250, |w| w.command(5));
    assert!(caught > 100, "{caught}");
}

#[test]
fn bash_agrees_on_random_symbols() {
    let (_, caught) = compare(ShellKind::Bash, 153, 700, Writer::symbols);
    assert!(caught > 10, "{caught}");
}

/// 退回 `sh` 時，兩種解讀都要算（FR-320-08）。
#[test]
fn sh_agrees_with_both_readings() {
    let (allowed, _) = compare(ShellKind::Sh, 219, 250, |w| w.mild(3));
    assert!(allowed > 20, "{allowed}");
    let (_, caught) = compare(ShellKind::Sh, 27, 250, |w| w.command(3));
    assert!(caught > 20, "{caught}");
    compare(ShellKind::Sh, 304, 250, Writer::symbols);
}

/// D-219 發現的差異寫法與 C22～C28；`aa` 有規則，`bb` 沒有。
#[test]
fn known_differences() {
    const COMMANDS: [&str; 44] = [
        "[[ a && b ]]; aa",
        "[[ a == a || b == c ]]; aa",
        "[[ -f f ]]; aa",
        "[[ abc =~ ^a(b|c) ]]; aa",
        "[[ a < bb ]]; aa",
        "[[ ( a && bb ) || c ]]; aa",
        "[[ 1 -eq 1 ]]; aa",
        "! [[ a ]]; aa",
        "if [[ a && b ]]; then aa; fi",
        "[ a = a ]; aa",
        "[[ $X == a ]]; aa",
        "[[ $(bb) ]]; aa",
        "[[ 'a[$(bb)]' -eq 0 ]]; aa",
        "[[ -v 'a[$(bb)]' ]]; aa",
        "[ -v 'a[$(bb)]' ]; aa",
        "(( 'a[$(bb)]' )); aa",
        "[[ a ]] 2>err; aa",
        "arr=(1 $(bb)); aa",
        "aa {a,b}",
        "aa $'a' bb",
        "aa <<< hi",
        "aa |& aa",
        "aa &>/dev/null",
        "aa &>/dev/null bb",
        "aa &>f bb",
        "aa 12>/dev/null",
        "aa $'\\'; bb #'",
        "aa $'\\' ; bb '",
        "aa \"$\\\n(bb)\"",
        "aa \\\n; bb",
        "aa <<E\n$(bb)\nE",
        "aa <<'E'\n$(bb)\nE",
        "aa <<E\nE\nbb",
        "aa ${ bb; }",
        "aa ${| bb; }",
        "y=${ bb; }; aa",
        "aa \"${ bb; }\"",
        "aa ${X:-'}'}; bb",
        "aa ${X:-'}\"'}; bb",
        "aa $['a[$(bb)]']",
        "if [[ a ]] then bb; fi",
        "[[ a =~ (x ]] ; y) ]] || bb",
        "aa # x\nbb",
        "aa a#b; bb",
    ];
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        let sandbox = Sandbox::new(shell);
        let mut allowed = 0;
        for command in COMMANDS {
            for granted in [&["aa"][..], &["aa", "bb"]] {
                allowed += usize::from(sandbox.check(command, granted).unwrap_or_else(|e| panic!("{shell:?}：{e}")).0);
            }
        }
        assert!(allowed >= 20, "{shell:?} {allowed}");
    }
}
