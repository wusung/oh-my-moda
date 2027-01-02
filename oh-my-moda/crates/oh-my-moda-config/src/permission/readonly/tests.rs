//! REQ-304 的判定測試：暫存目錄加假的執行檔，只判定、不執行。

use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;

use super::{judge, Place};
use crate::path_rules::{has_unclear_read_rule, Restrictions, Roots};
use crate::settings::PermissionsSettings;

pub(crate) mod builtins;
mod commands;
mod git;
mod git_reads;
mod hidden;
mod limits;
mod location;
mod macos;
mod paths;
mod ps;
#[cfg(target_os = "linux")]
mod real_programs;
mod rules;
mod syntax;

/// 清單內外的程式都放一份，才能確認拒絕不是因為找不到。
const PROGRAMS: &str = "awk base64 basename cargo cat cmp comm cut date df diff dirname docker du env file find fold free git grep head \
    hexdump hostname id jq less ls lsof make man md5sum mkdir more nice node nohup npm nproc od paste printenv ps python3 readlink \
    realpath rev rg rm sed seq sh sha1sum sha256sum sleep sort ss stat stdbuf strings tac tail tar tee time timeout top touch tr uname \
    uniq uptime wc which whoami xargs xxd nl column netstat tree gh";

struct Fx {
    _base: tempfile::TempDir,
    root: PathBuf,
    vars: HashMap<String, OsString>,
    permissions: PermissionsSettings,
    extra: Vec<PathBuf>,
    changed: bool,
    /// `blockReadsOutsideWorkingDirectories` 生效。
    block_reads: bool,
    /// 以 macOS 的清單判定。
    macos: bool,
    /// 目前目錄；`None` 為 `home/work`。
    cwd: Option<PathBuf>,
}

impl Fx {
    fn new() -> Self {
        let base = tempfile::Builder::new().prefix("ommd-d172-").tempdir().unwrap();
        let root = base.path().canonicalize().unwrap();
        let fx = Self {
            _base: base,
            root,
            vars: HashMap::new(),
            permissions: Default::default(),
            extra: Vec::new(),
            changed: false,
            block_reads: false,
            macos: false,
            cwd: None,
        };
        for dir in ["home/work/sub", "home/work/bin", "out", "bin"] {
            std::fs::create_dir_all(fx.at(dir)).unwrap();
        }
        for name in PROGRAMS.split_whitespace() {
            fx.program(&format!("bin/{name}"));
        }
        for file in ["home/work/a.txt", "home/work/b.txt", "home/work/sub/c.txt", "out/o.txt", "home/x"] {
            fx.put(file);
        }
        let (path, home) = (fx.at("bin"), fx.at("home"));
        fx.var("PATH", path).var("HOME", home)
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    fn put(&self, rel: &str) {
        std::fs::write(self.at(rel), "L1\n").unwrap();
    }

    fn program(&self, rel: &str) {
        self.put(rel);
        std::fs::set_permissions(self.at(rel), std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// `name` 在工作目錄內。
    fn link(&self, target: impl Into<PathBuf>, name: &str) {
        symlink(target.into(), self.at("home/work").join(name)).unwrap();
    }

    fn var(mut self, name: &str, value: impl Into<OsString>) -> Self {
        self.vars.insert(name.to_string(), value.into());
        self
    }

    /// `<P>`：工作目錄不含開頭斜線的絕對路徑。
    fn deny(mut self, rule: &str) -> Self {
        let work = self.at("home/work").display().to_string();
        self.permissions.deny.push(rule.replace("<P>", work.trim_start_matches('/')));
        self
    }

    fn judge(&self, command: &str) -> Result<(), String> {
        let (cwd, home) = (self.cwd.clone().unwrap_or_else(|| self.at("home/work")), self.at("home"));
        let roots = Roots { start: cwd.clone(), home: Some(home), ..Default::default() };
        let rules = Restrictions::new(&self.permissions, || roots);
        let mut dirs = vec![cwd.clone()];
        dirs.extend(self.extra.iter().cloned());
        judge(command, &Place {
            cwd: &cwd,
            dirs: &dirs,
            vars: &self.vars,
            rules: rules.as_ref(),
            unclear_rules: has_unclear_read_rule(&self.permissions),
            changed: self.changed,
            block_reads: self.block_reads,
            plan_mode: false,
            macos: self.macos,
        })
    }

    #[track_caller]
    fn read_only(&self, commands: &[&str]) {
        let wrong: Vec<_> = commands.iter().filter_map(|c| self.judge(c).err().map(|e| format!("{c:?}: {e}"))).collect();
        assert!(wrong.is_empty(), "應為唯讀：{wrong:#?}");
    }

    #[track_caller]
    fn asks(&self, commands: &[&str]) {
        let wrong: Vec<_> = commands.iter().filter(|c| self.judge(c).is_ok()).collect();
        assert!(wrong.is_empty(), "不應為唯讀：{wrong:#?}");
    }
}
