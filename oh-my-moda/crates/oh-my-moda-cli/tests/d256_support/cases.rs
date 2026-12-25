//! 由 ommd 執行一批命令，取得每個命令的結果與替身的紀錄。只能在 [`super::isolated`] 內使用。

use std::ffi::OsString;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::take_from;
use crate::sa314_support::{bash, Call, Env};

pub const BYPASS: &[&str] = &["--permission-mode", "bypassPermissions"];

// 拒絕訊息中的類別
pub const ROOT: &str = "the root directory: ";
pub const HOME_DIR: &str = "the home directory: ";
pub const HOME_PARENT: &str = "a parent of the home directory: ";
pub const HOME_ITEMS: &str = "all visible or all hidden items in the home directory: ";
pub const SYSTEM: &str = "a system directory: ";

/// 每個會話的命令數上限：對話越長，請求越大。
const PER_SESSION: usize = 12;
const GOT: &str = "/tmp/got";
/// 把替身的紀錄移到 `$1`，與其他命令分開。
const TAKE: &str = "mkdir -p \"$1\"\nfor f in /rec/*; do if [ -e \"$f\" ]; then mv \"$f\" \"$1\"; fi; done\n";

pub struct Outcome {
    pub command: String,
    pub code: i64,
    pub stdout: String,
    pub stderr: String,
    /// 工具結果的全文；命令在執行前被擋下時只有這一項。
    pub text: String,
    pub records: Vec<Vec<OsString>>,
}

impl Outcome {
    #[track_caller]
    fn check(&self, ok: bool, expected: &str) {
        assert!(ok, "{}\n應{expected}；替身：{:?}\n結果：{}", self.command, self.records, self.text);
    }

    /// 攔截：替身沒有被呼叫，stderr 說明類別。結束碼由外層的程式決定時不檢查。
    #[track_caller]
    pub fn intercepted(&self, what: &str) {
        let refused = format!("rm: refused by ommd: this would delete {what}");
        self.check(self.records.is_empty() && self.stderr.contains(&refused), &format!("攔截（{what}）"));
    }

    /// 最後一個命令是 `rm` 的腳本：攔截，而且結束碼 1。
    #[track_caller]
    pub fn refused(&self, what: &str) {
        self.intercepted(what);
        self.check(self.code == 1, "結束碼 1");
    }

    /// 替身收到完全相同的引數。
    #[track_caller]
    pub fn ran<A: Into<OsString> + Clone>(&self, args: &[A]) {
        let expected: Vec<OsString> = std::iter::once("rm".into()).chain(args.iter().cloned().map(Into::into)).collect();
        self.check(self.records == [expected] && self.code == 0 && self.stderr.is_empty(), "交給真正的 rm");
    }

    /// 替身至少被呼叫一次。
    #[track_caller]
    pub fn reached_rm(&self) {
        self.check(!self.records.is_empty(), "執行 rm");
    }
}

/// 依序執行 `commands`，每個都是一次 Bash 呼叫。
pub fn run_commands<C: AsRef<str>>(env: &Env, args: &[&str], commands: &[C]) -> Vec<Outcome> {
    assert!(std::env::var_os(super::INSIDE).is_some(), "只能在隔離內使用");
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    std::fs::write("/tmp/take.sh", TAKE).unwrap();
    let mut out = Vec::new();
    for chunk in commands.chunks(PER_SESSION) {
        let dirs: Vec<String> = chunk.iter().map(|_| format!("{GOT}/{}", NEXT.fetch_add(1, Ordering::SeqCst))).collect();
        let calls: Vec<Call> = chunk.iter().zip(&dirs).flat_map(|(c, dir)| [bash(c.as_ref()), bash(&format!("sh /tmp/take.sh {dir}"))]).collect();
        let run = env.print(args, calls);
        for (i, (command, dir)) in chunk.iter().zip(&dirs).enumerate() {
            let (text, _) = run.result(2 * i);
            let result: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
            let field = |name: &str| result[name].as_str().unwrap_or_default().to_string();
            assert!(Path::new(dir).is_dir(), "沒有取得紀錄：{}", run.result(2 * i + 1).0);
            out.push(Outcome {
                command: command.as_ref().to_string(),
                code: result["status"].as_i64().unwrap_or(-1),
                stdout: field("stdout"),
                stderr: field("stderr"),
                text,
                records: take_from(Path::new(dir)),
            });
        }
    }
    out
}

/// 每個腳本寫成檔案再執行，執行前的判定看不到內容。以 `#bash` 開頭的由 bash 執行，其他由 `sh`。
pub fn run_scripts<S: AsRef<str>>(env: &Env, args: &[&str], scripts: &[S]) -> Vec<Outcome> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    std::fs::create_dir_all("/tmp/scripts").unwrap();
    let commands: Vec<String> = scripts.iter().map(|script| {
        let path = format!("/tmp/scripts/{}.sh", NEXT.fetch_add(1, Ordering::SeqCst));
        std::fs::write(&path, script.as_ref()).unwrap();
        format!("{} {path}", if script.as_ref().starts_with("#bash") { "bash" } else { "sh" })
    }).collect();
    let mut out = run_commands(env, args, &commands);
    out.iter_mut().zip(scripts).for_each(|(o, script)| o.command = script.as_ref().to_string());
    out
}

/// 在 bypassPermissions 執行一個腳本。
pub fn run_script(env: &Env, script: &str) -> Outcome {
    run_scripts(env, BYPASS, &[script]).remove(0)
}

/// 使攔截程式無法使用，命令照常執行：用來確認案例真的會執行到 `rm`。
pub fn without_guard(env: &Env) {
    std::fs::write(env.at("home/.ommd/rm-guard"), "").unwrap();
}

pub fn env() -> Env {
    Env::new().var("OMMD_TRUST_WORKSPACE", "1")
}
