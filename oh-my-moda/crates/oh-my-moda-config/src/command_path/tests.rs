use super::*;
use std::os::unix::fs::{symlink, PermissionsExt};
use tempfile::TempDir;

/// `proj`（工作目錄）、`extra`（`--add-dir`）、`sys`（系統目錄）。
struct Fx {
    _tmp: TempDir,
    base: PathBuf,
}

impl Fx {
    fn new() -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-d140-").tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for d in ["proj/bin", "extra", "sys", "sys2"] {
            std::fs::create_dir_all(base.join(d)).unwrap();
        }
        let fx = Fx { _tmp: tmp, base };
        fx.file("sys/tool", 0o755);
        fx
    }
    fn file(&self, rel: &str, mode: u32) {
        std::fs::write(self.base.join(rel), "").unwrap();
        std::fs::set_permissions(self.base.join(rel), std::fs::Permissions::from_mode(mode)).unwrap();
    }
    /// PATH 元件中的 `@` 代表 base。
    fn outside(&self, name: &str, path: &str) -> bool {
        let path = path.replace('@', self.base.to_str().unwrap());
        let dirs = [self.base.join("proj"), self.base.join("extra")];
        runs_outside_dirs(name, Some(path.as_ref()), &self.base.join("proj"), &dirs)
    }
}

#[test]
fn system_command_is_outside() {
    let fx = Fx::new();
    assert!(fx.outside("tool", "@/sys"));
    assert!(fx.outside("tool", "@/missing:@/proj/bin:@/sys"), "工作目錄內沒有同名檔");
    assert!(fx.outside("tool", "../sys"), "相對元件以 cwd 計算");
}

#[test]
fn unresolved_or_path_names_are_not_outside() {
    let fx = Fx::new();
    assert!(!fx.outside("nope", "@/sys"));
    assert!(!fx.outside("../sys/tool", "@/sys"));
    assert!(!fx.outside("", "@/sys"));
    let dirs = [fx.base.join("proj")];
    assert!(!runs_outside_dirs("tool", None, &dirs[0], &dirs));
}

#[test]
fn first_match_inside_working_dirs_wins() {
    let fx = Fx::new();
    fx.file("proj/bin/tool", 0o755);
    fx.file("proj/tool", 0o755);
    fx.file("extra/tool", 0o755);
    for path in ["@/proj/bin:@/sys", "bin:@/sys", ":@/sys", ".:@/sys", "@/extra:@/sys", "@/sys2/../proj/bin:@/sys"] {
        assert!(!fx.outside("tool", path), "{path}");
    }
    assert!(fx.outside("tool", "@/sys:@/proj/bin:"), "系統目錄在前");
}

#[test]
fn symlinks_are_checked_at_both_ends() {
    let fx = Fx::new();
    fx.file("proj/bin/real", 0o755);
    symlink("../proj/bin/real", fx.base.join("sys2/tool")).unwrap();
    symlink("../../sys/tool", fx.base.join("proj/bin/tool")).unwrap();
    symlink("proj/bin", fx.base.join("binlink")).unwrap();
    for path in ["@/sys2", "@/proj/bin", "@/binlink"] {
        assert!(!fx.outside("tool", path), "{path}");
    }
}

#[test]
fn skips_directories_and_non_executables() {
    let fx = Fx::new();
    fx.file("proj/bin/tool", 0o644);
    std::fs::create_dir(fx.base.join("proj/tool")).unwrap();
    assert!(fx.outside("tool", "@/proj/bin::@/sys"));
}
