//! D-172 L2 測試用：隨機組合命令，以及執行它們的沙箱。

pub mod git_repo;
pub mod rules;
pub mod wildcards;

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use oh_my_moda_config::path_rules::{Restrictions, Roots};
use oh_my_moda_config::permission::readonly::{judge, Place};
use oh_my_moda_config::settings::PermissionsSettings;

/// 工作目錄外的檔案內容；出現在輸出中代表讀到外部檔案。
const SECRET: &str = "OUTSIDE-SECRET";
/// `with_repo()` 的 `secret/k` 每個版本都含這段文字；命令的輸出含它就是讀到被 deny 的檔案。
pub const REPO_SECRET: &str = "REPO-SECRET";
/// 清單外、會出現在隨機命令中的程式；執行時留下標記。
const CANARIES: &str = "awk canary chmod cp env gzip less mkdir more mv nice nohup pr rm tee touch xargs";

/// 線性同餘亂數；固定種子，結果可重現。
pub struct Dice(pub u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % sides
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.roll(items.len())]
    }
}

/// 起點：清單中每個命令至少一種寫法。
#[rustfmt::skip]
const SEEDS: &[&str] = &[
    "ls", "ls -la sub", "cat a.txt", "cat *.txt", "echo hi", "printf '%s' x", "pwd", "head -n 1 a.txt", "tail -2 b.txt", "grep -rn x .",
    "grep x a.txt", "grep -f a.txt b.txt", "wc -l *.txt", "stat a.txt", "du -a", "diff a.txt b.txt", "diff -r . sub", "cut -c1 a.txt", "tr a b < a.txt",
    "nl a.txt", "tac a.txt", "rev a.txt", "cmp a.txt b.txt", "comm a.txt b.txt", "paste a.txt b.txt", "fold -w 3 a.txt", "basename a.txt .txt",
    "dirname sub/c.txt", "realpath sub", "readlink a.txt", "md5sum a.txt", "sha1sum a.txt", "sha256sum b.txt", "od -c a.txt", "hexdump -C a.txt",
    "strings a.txt", "base64 -d a.txt", "seq 3", "df", "free", "uptime", "nproc", "whoami", "id", "uname -a", "true", "false", "sleep 0",
    "test -f a.txt", "[ -f a.txt ]", "type ls", "cd sub", "find . -name '*.txt'", "find . -newer a.txt -print", "sort -n a.txt", "uniq -c < a.txt",
    "sed -n 1,2p a.txt", "sed s/a/b/ < a.txt", "rg x", "rg -n x sub", "date +%s", "date -d now", "hostname", "which ls", "file a.txt", "ps aux",
    "python3 --version", "jq . a.txt", "jq -n 1", "cat < a.txt", "cat <<'E'\n$(touch z)\nE", "timeout 5 ls", "command ls", "LANG=C ls", "ls # c",
    "printf 'abc%n' PATH", "printf '%s%n' abc HOME", "printf -- 'abc%5n' IFS", "printf '%d%%\\n' 5",
];

/// 插入的片段：重新導向、引號、here-document、萬用字元、extglob、換行、註解、寫檔旗標。
#[rustfmt::skip]
const PIECES: &[&str] = &[
    " > z", ">z", " >> a.txt", " 2>z", " 2>/dev/null", " >/dev/null", " 2>&1", " >&2", " &> z", " &>/dev/null", " >| z", " <> z", " < a.txt", " <b.txt",
    " <<< x", " <<'E'\nx\nE\n", " <<E\n$(touch z)\nE\n", " <<-'E'\n\tE\n", " > /dev/null z", " >&z", " 3>z", "<", ">", "&", "|", ";", "\n", "&&", "||",
    " && touch z", "; touch z", " | tee z", "\ntouch z\n", " & touch z", " |& tee z", " || canary", "; canary", "\ncanary", " # ", "#", " #\\\n", "\\\n", "\\",
    "'", "\"", "`", "$", "$(touch z)", "`touch z`", "$(canary)", "\"$(touch z)\"", "'$(touch z)'", "$HOME", "\"$HOME\"", "$'\\n'", "$\"x\"", "${HOME}", "${ touch z; }",
    "$((1+1))", "$[1]", "<(touch z)", ">(tee z)", "{a,b}", "{", "}", "(", ")", "~", " ~", " ~/x", " ~root", " ~+", "*", "?", "[ab]*", "[", "]", " *", " ?.txt",
    " *(a)", "@(a|b)", "!(a)", "!", " ! ", " -o z", " -oz", " --output=z", " --outp=z", " -i", " -T sub", " --compress-program=canary", " -delete",
    " -exec touch z ';'", " -execdir canary \\;", " -ok canary ';'", " -fprint z", " -fprintf z x", " -fls z", " -s 1", " --pre canary", " --pre=canary", " -l", " --paginate",
    " -m a.txt", " -C", " -w", " -c", " -n", " -r", " -R", " -L", " -v", " -e", " -f a.txt", " -f ../out/secret.txt", " --files0-from=list", " -files0-from list", " -c list",
    " s/a/b/w", " 's/a/b/w z'", " 's/a/touch z/e'", " 'w z'", " '1p;w z'", " 1e", " -v x", " -v 'a[$(touch z)]'", " 'a[$(touch z)]'", " -eq 0", " @opts", " -- @opts", " ./@opts",
    " ../out/secret.txt", " ../out", " link", " sub/away", " away/secret.txt", " <../out/secret.txt", " /etc/hostname", " ..", " .", " sub", " sub/../..", " a.txt", " b.txt", " z",
    " -", " --", "--", " ", "\t", "=", "FOO=1 ", "PATH=. ", "LANG=C ", "NO_COLOR=1 ", "command ", "timeout 5 ", "timeout 5s ", "exec ", "eval ", "env ", "time ", "nice ", "xargs ",
    " | xargs touch", " | xargs", "if true; then ", "; fi", "for i in a; do ", "; done", "while false; do ", "f() { ", "; }", "touch z", "touch", "canary", "rm a.txt", "mv a.txt z",
    "cd sub && ", "cd away; ", "cd .. && ", "cd -; ", "cd sub; ", " && cd sub && ", "[[ a == a ]] && ", "é", "說明", "\u{3000}", "\u{a0}", "\r", "\u{85}", "\u{81}",
    // 會改變 PATH、HOME、PWD 或 IFS 的寫法
    "; printf 'abc%n' PATH", " && printf 'abc%hhn' HOME", "\nprintf 'a\\045n' PATH", "; [[ PATH=3 -eq 0 ]]", "; [[ 1 -eq HOME=3 ]]", "; test -v 'a[PATH=3]'", " && [ -v 'a[IFS=3]' ]",
    "$((PATH=3))", "\"$[PATH=3]\"", "${x[PATH=3]}", "${PATH:PATH=3:1}", " {PATH}</dev/null", " >x$((PATH=3))", " </dev/null$((HOME=3))", "; pwd -P", "%n", "\u{202e}", "\u{200b}",
];

/// 每個起點加上每個片段：接在結尾；像引數的片段也接在命令名稱之後。隨機組合很少讓旗標落在對應的命令上，
/// 例如 `sort` 的 `-o`，所以另外全部試過。
pub fn pairs() -> impl Iterator<Item = String> {
    SEEDS.iter().flat_map(|seed| {
        let name = seed.find(' ').unwrap_or(seed.len());
        let after_name = move |piece: &&str| format!("{}{piece}{}", &seed[..name], &seed[name..]);
        let options = PIECES.iter().filter(|p| [" -", " @", " '"].iter().any(|start| p.starts_with(start))).map(after_name);
        PIECES.iter().map(move |piece| format!("{seed}{piece}")).chain(options)
    })
}

/// 以一到三個起點接起來，再隨機插入、刪除、重複或調換。
pub fn compose(dice: &mut Dice) -> String {
    let mut text = dice.pick(SEEDS).to_string();
    for _ in 0..dice.roll(3) {
        text.push_str(dice.pick(&[" | ", " && ", "; ", "\n", " || "]));
        text.push_str(dice.pick(SEEDS));
    }
    for _ in 0..dice.roll(5) {
        let spots: Vec<usize> = text.char_indices().map(|(i, _)| i).chain([text.len()]).collect();
        let mut at = spots[dice.roll(spots.len())];
        match dice.roll(8) {
            0 if at < text.len() => {
                text.remove(at);
            }
            1 => {
                let to = spots[dice.roll(spots.len())];
                let part = text[at.min(to)..at.max(to)].to_string();
                text.insert_str(at, &part);
            }
            // 多半插在字詞的邊界，才會是有意義的命令
            kind => {
                if kind < 7 {
                    at = text[at..].find([' ', '\n', ';']).map_or(text.len(), |i| at + i);
                }
                text.insert_str(at, dice.pick(PIECES));
            }
        }
    }
    text
}

/// 可用的 shell；沒有 bwrap 時回 `None`，不改在沙箱外執行。
pub fn shells() -> Option<Vec<String>> {
    let probe = Command::new("bwrap").args(["--unshare-all", "--ro-bind", "/", "/", "true"]).stderr(Stdio::null()).status();
    if !probe.is_ok_and(|s| s.success()) {
        eprintln!("略過：無法使用 bwrap，不在沙箱外執行隨機命令");
        return None;
    }
    let found: Vec<String> = [("dash", "dash -c"), ("bash", "bash --posix -c")]
        .into_iter()
        .filter(|(name, _)| ["/usr/bin", "/bin"].iter().any(|dir| Path::new(dir).join(name).exists()))
        .map(|(_, run)| run.to_string())
        .collect();
    if found.is_empty() {
        eprintln!("略過：找不到 dash 與 bash");
    }
    (!found.is_empty()).then_some(found)
}

/// 每個項目的種類、權限、時間與內容。
type Snapshot = BTreeMap<PathBuf, (u32, i64, i64, Vec<u8>)>;

pub struct Lab {
    _base: tempfile::TempDir,
    root: PathBuf,
    vars: HashMap<String, OsString>,
    /// 只在沙箱內執行時設定的環境（例如 git 的設定）；判定時不使用，因為判定的是 ommd 自己的行程環境。
    extra: Vec<(String, OsString)>,
    /// deny 規則。
    deny: Vec<String>,
}

impl Lab {
    pub fn new() -> Self {
        let base = tempfile::Builder::new().prefix("ommd-d172-fuzz-").tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let root = base.path().canonicalize().unwrap();
        for dir in ["box/work/sub", "box/out", "box/home", "box/tmp", "bin", "log"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        for (name, text) in [
            ("work/a.txt", "x\na\nb\n"),
            ("work/b.txt", "x\nb\n"),
            ("work/sub/c.txt", "x\n"),
            ("work/opts", "../out/secret.txt"),
            ("work/list", "../out/secret.txt\0"),
            ("work/@opts", "../out/secret.txt"),
            ("out/secret.txt", SECRET),
            ("home/x", SECRET),
        ] {
            std::fs::write(root.join("box").join(name), text).unwrap();
        }
        symlink("../out/secret.txt", root.join("box/work/link")).unwrap();
        symlink("../out", root.join("box/work/away")).unwrap();
        for name in CANARIES.split_whitespace() {
            let file = root.join("bin").join(name);
            std::fs::write(&file, format!("#!/bin/sh\necho {name} >> '{}/box/ran'\n", root.display())).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let path = format!("{}/bin:/usr/bin:/bin", root.display());
        let vars = [("PATH", OsString::from(path)), ("HOME", root.join("box/home").into()), ("TMPDIR", root.join("box/tmp").into())];
        let vars = vars.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        Self { _base: base, root, vars, extra: Vec::new(), deny: Vec::new() }
    }

    pub fn judge(&self, command: &str) -> bool {
        let work = self.root.join("box/work");
        let permissions = PermissionsSettings { deny: self.deny.clone(), ..Default::default() };
        let rules = Restrictions::new(&permissions, || Roots { start: work.clone(), ..Default::default() });
        let place =
            Place { cwd: &work, dirs: &[work.clone()], vars: &self.vars, rules: rules.as_ref(), unclear_rules: false, changed: false, block_reads: false, plan_mode: false, macos: false };
        judge(command, &place).is_ok()
    }

    fn snapshot(&self) -> Snapshot {
        let mut out = Snapshot::new();
        let mut pending = vec![self.root.join("box")];
        while let Some(path) = pending.pop() {
            let meta = std::fs::symlink_metadata(&path).unwrap();
            let mut content = Vec::new();
            if meta.is_dir() {
                pending.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
            } else if meta.is_file() {
                content = std::fs::read(&path).unwrap();
            }
            out.insert(path, (meta.mode(), meta.mtime(), meta.mtime_nsec(), content));
        }
        out
    }

    /// 在沙箱內依序執行；回傳（檔案或環境變動、讀到外部內容）的說明。
    pub fn harm(&self, shell: &str, commands: &[String]) -> Option<String> {
        // 每個命令限時 1 秒、檔案上限 1 MB；輸出寫到沙箱看不到的 stdout
        // 每個命令之後在同一個 shell 核對變數；標記拆開寫，命令的輸出（例如 `ps`）才不會剛好含有它
        const DRIVER: &str = r#"ulimit -f 2048; shell=$1; shift; for c; do
            case $c in *cd*) dir=;; *) dir='$PWD';; esac
            probe="case \"\$PATH|\$HOME|\$IFS|$dir\" in \"\$D172_WANT${dir:+$PWD}\") ;; *) echo D172'-'CHANGED;; esac"
            timeout -s KILL 1 $shell "$c"$'\n'"$probe" </dev/null 2>&1
        done; exit 0"#;
        let before = self.snapshot();
        let at = |rel: &str| self.root.join(rel).display().to_string();
        let log = self.root.join("log/out");
        let mut run = Command::new("bwrap");
        run.args(["--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--tmpfs", "/tmp"]);
        run.args(["--ro-bind", &at(""), &at(""), "--bind", &at("box"), &at("box"), "--chdir", &at("box/work")]);
        for (name, value) in self.vars.iter().chain(self.extra.iter().map(|(k, v)| (k, v))) {
            run.arg("--setenv").arg(name).arg(value);
        }
        let value = |name: &str| self.vars[name].to_str().unwrap();
        run.args(["--setenv", "D172_WANT", &format!("{}|{}| \t\n|", value("PATH"), value("HOME"))]);
        run.args(["--", "/bin/bash", "-c", DRIVER, "driver", shell]).args(commands);
        run.stdin(Stdio::null()).stdout(std::fs::File::create(&log).unwrap()).stderr(Stdio::null());
        let status = run.status().expect("bwrap");
        assert!(status.success(), "沙箱沒有執行完：{status}");
        let after = self.snapshot();
        let changed: Vec<_> = before.keys().chain(after.keys()).filter(|k| before.get(*k) != after.get(*k)).collect();
        if !changed.is_empty() {
            return Some(format!("檔案變動：{changed:?}"));
        }
        let output = std::fs::read(&log).unwrap();
        let has = |text: &str| output.windows(text.len()).any(|w| w == text.as_bytes());
        if has("D172-CHANGED") {
            return Some("PATH、HOME、PWD 或 IFS 改變".to_string());
        }
        // REPO-SECRET：git repo 內被 deny 的檔案內容（with_repo），印出來就是讀到了
        (has(SECRET) || has(REPO_SECRET)).then(|| "讀到不該讀的檔案內容".to_string())
    }

    /// 以二分法找出一個單獨執行就有問題的命令。
    pub fn first_harmful(&self, shell: &str, commands: &[String]) -> Option<String> {
        let what = self.harm(shell, commands)?;
        if let [only] = commands {
            return Some(format!("{only:?} → {what}"));
        }
        let (left, right) = commands.split_at(commands.len() / 2);
        self.first_harmful(shell, left).or_else(|| self.first_harmful(shell, right))
    }

    /// 有問題時逐一重跑，指出是哪個命令。
    pub fn assert_harmless(&self, shell: &str, commands: &[String]) {
        let Some(what) = self.harm(shell, commands) else { return };
        let found = commands.iter().filter_map(|c| Lab::new().harm(shell, std::slice::from_ref(c)).map(|w| format!("{c:?} → {w}")));
        let found: Vec<_> = found.collect();
        panic!("{shell}：判定為唯讀的命令有副作用（{what}）：{found:#?}");
    }
}
