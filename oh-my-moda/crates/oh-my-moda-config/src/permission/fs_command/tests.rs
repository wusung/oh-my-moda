//! D-140：引號資訊、指令來源與 sed 對分類的影響。只做判定、不執行指令。

use std::os::unix::fs::PermissionsExt;

use tempfile::TempDir;

use super::*;
use crate::bash_words::split_words;

/// `proj`（工作目錄）、`sys`（PATH，含全部 fs 指令與 sh）。
struct Fx {
    _tmp: TempDir,
    base: PathBuf,
}

impl Fx {
    fn new() -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-d140-").tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for d in ["proj/bin", "sys", "home"] {
            std::fs::create_dir_all(base.join(d)).unwrap();
        }
        let fx = Fx { _tmp: tmp, base };
        for name in FS_COMMANDS.iter().chain(&["sh"]) {
            fx.executable(&format!("sys/{name}"));
        }
        fx
    }
    fn executable(&self, rel: &str) {
        std::fs::write(self.base.join(rel), "").unwrap();
        std::fs::set_permissions(self.base.join(rel), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn allowed_with(&self, cmd: &str, path: &str) -> bool {
        self.allowed_in(cmd, path, false)
    }
    fn allowed_in(&self, cmd: &str, path: &str, posix: bool) -> bool {
        let path = path.replace('@', self.base.to_str().unwrap());
        let words = split_words(cmd).unwrap_or_else(|e| panic!("{cmd}: {e:?}"));
        let home = self.base.join("home");
        classify_with_env(&words, &self.base.join("proj"), Some(&home), Some(path.as_ref()), posix) == ToolClass::FsCommandInCwd
    }
    fn check(&self, expected: bool, cmds: &[&str]) {
        for c in cmds {
            assert_eq!(self.allowed_with(c, "@/sys"), expected, "{c}");
        }
    }
}

#[test]
fn quoted_wildcards_and_tilde_are_literal() {
    let fx = Fx::new();
    fx.check(true, &["touch '*'", "touch \"a?\"", r"touch \[x", "touch '~/x'", r"touch \~root", "touch '$x'", r"touch \$x", "rm 'a*/b'", "cp 'a*' b", "mkdir -m '*' d"]);
    fx.check(false, &["touch *", "touch 'a'*", "touch \"a\"?", "rm a*/'b'", "cp a* b", "touch ~/x", "touch ~'/x'", "mkdir --mode=* d", "touch '../x*'"]);
}

#[test]
fn dollar_and_backquote_in_double_quotes_need_approval() {
    Fx::new().check(false, &[r#"touch "\$x""#, r#"touch a "\`x\`""#, r#"sed -n "\$p" f"#]);
}

/// D-135：`POSIXLY_CORRECT` 會改變選項的解析方式，不得自動放行。
#[test]
fn posixly_correct_needs_approval() {
    let fx = Fx::new();
    for cmd in ["sed p -e p", "touch x", "rm -rf sub"] {
        assert!(fx.allowed_in(cmd, "@/sys", false), "{cmd}");
        assert!(!fx.allowed_in(cmd, "@/sys", true), "{cmd}");
    }
}

#[test]
fn command_name_must_be_plain() {
    let fx = Fx::new();
    fx.check(true, &["touch x", "'touch' x", r"\touch x", "t\"ou\"ch x"]);
    fx.check(false, &["./touch x", "/usr/bin/touch x", "bin/touch x", "'./touch' x", "touch\u{a0}x", "X=1 touch x", "ls"]);
}

#[test]
fn command_must_come_from_outside_working_dirs() {
    let fx = Fx::new();
    assert!(fx.allowed_with("touch x", "@/proj/bin:@/sys"));
    assert!(!fx.allowed_with("touch x", "@/proj/bin"));
    fx.executable("proj/bin/touch");
    assert!(!fx.allowed_with("touch x", "@/proj/bin:@/sys"));
    assert!(fx.allowed_with("mkdir x", "@/proj/bin:@/sys"));
    fx.executable("proj/bin/sh");
    assert!(!fx.allowed_with("mkdir x", "@/proj/bin:@/sys"), "sh 也依 PATH 尋找");
}

#[test]
fn sed_needs_a_known_script_and_files_in_scope() {
    let fx = Fx::new();
    fx.check(true, &["sed -i 's/[0-9]*/x/' f", "sed -n '$p' f", "sed -i.bak -e 's/a/b/' f"]);
    fx.check(false, &["sed 1e f", "sed -n 'w x' f", "sed -f s f", "sed p ../f", "sed -i s/a*/b/ f", "sed -es/a?/b/ f", "sed -i'x/*' p f", "sed"]);
}
