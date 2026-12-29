//! D-194：推得的變數內容與真正的 shell 比對。推論為確定時必須與實際相同；推論為未知一律可接受。
//!
//! 命令最內層只以 `printf` 印出變數，在空的暫存目錄執行；`sudo` 是暫存目錄中的替身，以絕對路徑執行。

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::bash_script::{Form, ShellKind, ShellWord, Simple, Source, UNKNOWN};
use crate::permission::protected::later;
use crate::permission::protected::walk::{State, Visitor};

const NAMES: [&str; 4] = ["D", "E", "HOME", "PWD"];
const PRINT: &str = r#"printf "<%s|%s|%s|%s>" "$D" "$E" "$HOME" "$PWD""#;
/// 執行的命令個數，分成兩份同時執行。
const COMMANDS: usize = 700;

/// 對一個變數的推論。
#[derive(Debug, Clone, PartialEq)]
enum Claim {
    /// 一定是其中一種。
    OneOf(Vec<String>),
    /// 看不出內容，但不是空的。
    NotEmpty,
    Unknown,
}

impl Claim {
    fn allows(&self, actual: &str) -> bool {
        match self {
            Claim::OneOf(values) => values.iter().any(|v| v == actual),
            Claim::NotEmpty => !actual.is_empty(),
            Claim::Unknown => true,
        }
    }
}

/// 記下每次走到 `printf` 時的推論；一個命令可能有兩種讀法。
struct Prints<'a> {
    home: &'a Path,
    found: Vec<Vec<Claim>>,
}

impl Prints<'_> {
    fn claim(&self, word: &ShellWord, state: &State) -> Claim {
        let pwd: Vec<_> = state.dirs.iter().map(|d| d.as_ref().map(|d| d.logical.as_path())).collect();
        let (values, complete) = state.vars.values(word, Some(self.home), &pwd, &state.budgets.targets);
        let unknown: Vec<_> = values.iter().flat_map(|v| &v.0).filter(|c| c.c == UNKNOWN).collect();
        let guarded = |s: &Option<Source>| matches!(s, Some(Source::Variable { form: Form::Guarded, .. }));
        match () {
            () if !complete => Claim::Unknown,
            () if unknown.is_empty() => Claim::OneOf(values.iter().map(ShellWord::text).collect()),
            () if unknown.iter().all(|c| guarded(&c.source)) => Claim::NotEmpty,
            () => Claim::Unknown,
        }
    }
}

impl Visitor for Prints<'_> {
    fn redirects(&mut self, _: &Simple, _: &State) {}
    fn command(&mut self, name: &str, args: &[ShellWord], state: &State, _: Option<&ShellWord>) {
        if name == "printf" {
            self.found.push(args.iter().skip(1).map(|w| self.claim(w, state)).collect());
        }
    }
    fn opaque(&mut self, _: &Simple) {}
}

struct Random {
    seed: u64,
    sudo: String,
}

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % n as u64) as usize
    }

    fn pick(&mut self, from: &[&'static str]) -> &'static str {
        from[self.below(from.len())]
    }

    fn set(&mut self) -> String {
        let name = self.pick(&["D", "D", "D", "E", "HOME"]);
        format!("{name}={}", self.pick(&["sub", "sub", "a/b", "a/b", "x.y", "x.y", "/", "/", "", "$E", "\"$D\"", "$(pwd)"]))
    }

    fn sets(&mut self) -> String {
        (0..self.below(4)).map(|_| self.set() + " ").collect()
    }

    /// 執行前的設定。
    fn prelude(&mut self) -> String {
        let set = self.set();
        match self.below(9) {
            0 => format!("{set}; "),
            1 | 2 => format!("export {set}; "),
            3 => format!("{set}; export D; "),
            4 => format!("{}; ", self.pick(&["unset D", "export -n D", "unset HOME", "cd sub", "cd ..", "true | export D=a"])),
            5 => format!("{} && export {set}; ", self.pick(&["true", "false"])),
            6 => format!("{{ {set}; }}; "),
            _ => String::new(),
        }
    }

    /// 一個包裝；`builtin` 表示目前由 shell 直接執行，可以用內建指令。
    fn wrapper(&mut self, builtin: &mut bool) -> String {
        if *builtin && self.below(3) == 0 {
            let wrapper = self.pick(&["exec -c", "exec -c", "exec -c -a x", "exec -ca x", "exec", "exec -a x", "command", "time", "builtin exec -c", "command exec -c"]);
            *builtin = wrapper == "command";
            // 不用 `exec -l`：登入 shell 會讀取本機的 /etc/profile，慢而且內容不固定
            // 只有 `time` 之後還可以設定
            return if wrapper == "time" { format!("time {}", self.sets()) } else { format!("{wrapper} ") };
        }
        *builtin = false;
        match self.below(10) {
            0 => format!("env {}", self.sets()),
            1 => format!("env {} {}", self.pick(&["-i", "-", "--ignore-environment"]), self.sets()),
            2 => format!("env {} {}", self.pick(&["-u D", "-uE", "--unset=HOME", "-u D -u E"]), self.sets()),
            3 | 4 => {
                let (option, sets) = (self.pick(&["", "-E ", "-u root "]), self.sets());
                format!("{} {option}{sets}", self.sudo)
            }
            5 => self.pick(&["nice -n 1 ", "nohup ", "timeout 50 ", "setsid ", "stdbuf -oL "]).to_string(),
            6 => self.pick(&["xargs ", "xargs -n 1 ", "xargs --process-slot-var=D "]).to_string(),
            7 => "find . -maxdepth 0 -exec ".to_string(),
            8 => "env -C sub ".to_string(),
            _ => String::new(),
        }
    }

    /// `layers` 層腳本，最內層印出變數。
    fn script(&mut self, layers: usize) -> String {
        let prelude: String = (0..self.below(3)).map(|_| self.prelude()).collect();
        if layers == 0 {
            return format!("{prelude}{PRINT}");
        }
        let (mut launch, mut builtin) = (self.sets(), true);
        for _ in 0..self.below(4) {
            launch += &self.wrapper(&mut builtin);
        }
        let inner = self.script(layers - 1);
        let quoted = match self.below(4) {
            0 => format!("\"{}\"", inner.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$")),
            // 外層先展開
            1 => format!("\"{}\"", inner.replace('\\', "\\\\").replace('"', "\\\"")),
            _ => format!("'{}'", inner.replace('\'', "'\\''")),
        };
        let shell = self.pick(&["sh", "bash", "bash --posix"]);
        let ends = launch.matches(" -exec ").count();
        format!("{prelude}{launch}{shell} -c {quoted}{}", " \\;".repeat(ends.min(1)))
    }
}

/// 實際印出的內容；沒有執行到 `printf` 時回 `None`。
fn actual(command: &str, cwd: &Path, home: &Path) -> Option<Vec<String>> {
    let mut shell = Command::new("bash");
    shell.args(["-c", command]).current_dir(cwd).env_clear().env("PATH", "/usr/bin:/bin").env("HOME", home);
    let out = shell.stdin(Stdio::null()).stderr(Stdio::null()).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let start = text.rfind('<')?;
    Some(text[start + 1..].strip_suffix('>')?.split('|').map(str::to_string).collect())
}

#[derive(Default)]
struct Tally {
    compared: usize,
    certain: usize,
    wrong: Vec<String>,
}

fn compare(commands: &[String], cwd: &Path, home: &Path) -> Tally {
    let mut tally = Tally::default();
    for command in commands {
        let mut prints = Prints { home, found: Vec::new() };
        later::visit(&mut prints, command, ShellKind::Bash, cwd, Some(home));
        let Some(actual) = actual(command, cwd, home) else { continue };
        for (i, value) in actual.iter().enumerate() {
            let claims: Vec<_> = prints.found.iter().filter_map(|found| found.get(i)).collect();
            tally.compared += usize::from(i < 2);
            tally.certain += usize::from(i < 2 && !claims.is_empty() && claims.iter().all(|c| matches!(c, Claim::OneOf(_))));
            // 兩種讀法只要有一種與實際相同
            if !claims.is_empty() && !claims.iter().any(|c| c.allows(value)) {
                tally.wrong.push(format!("${} 實際為 {value:?}，推論為 {claims:?}：{command}", NAMES[i]));
            }
        }
    }
    tally
}

#[test]
fn certain_values_match_the_real_shell() {
    let _alone = super::alone();
    let tmp = tempfile::Builder::new().prefix("ommd-d194-env-").tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    let (cwd, home, sudo) = (base.join("proj"), base.join("home"), base.join("sudo"));
    for dir in [&cwd.join("sub/sub"), &home] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let script = "#!/bin/sh\nkeep=-i\nwhile :; do case $1 in -E) keep=; shift;; -u) shift 2;; *) break;; esac; done\nexec /usr/bin/env $keep \"$@\"\n";
    std::fs::write(&sudo, script).unwrap();
    std::fs::set_permissions(&sudo, std::fs::Permissions::from_mode(0o755)).unwrap();

    let mut random = Random { seed: 0x0D19_4E4E_0D19_4E4E, sudo: sudo.to_str().unwrap().to_string() };
    let commands: Vec<String> = (0..COMMANDS).map(|i| random.script(1 + i % 3)).collect();
    // 暫存目錄的隨機後綴可能含 `rm`，sudo 的完整路徑會寫進命令；檢查前去掉 sudo 路徑（檢查本身保留）。
    let sudo_path = sudo.to_str().unwrap();
    assert!(commands.iter().all(|c| !c.replace(sudo_path, "").contains("rm")));
    let tallies: Vec<Tally> = std::thread::scope(|scope| {
        let parts: Vec<_> = commands.chunks(COMMANDS.div_ceil(2)).map(|part| scope.spawn(|| compare(part, &cwd, &home))).collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    let sum = |count: fn(&Tally) -> usize| tallies.iter().map(count).sum::<usize>();
    let (compared, certain) = (sum(|t| t.compared), sum(|t| t.certain));
    let wrong: Vec<_> = tallies.iter().flat_map(|t| &t.wrong).collect();
    println!("比對 {compared} 個變數，推論為確定的 {certain} 個，不符 {} 個", wrong.len());
    assert!(wrong.is_empty(), "推論與實際不同：{} 個\n{wrong:#?}", wrong.len());
    // 不能因為全部變成未知而通過
    assert!(compared >= COMMANDS && certain * 4 >= compared, "比對 {compared}，確定 {certain}");
}
