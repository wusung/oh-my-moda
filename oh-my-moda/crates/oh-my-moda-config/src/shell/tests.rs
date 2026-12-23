use super::project_env::is_blocked;
use super::*;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::time::{Duration, Instant};

const REAL: &str = "/bin/bash";

struct Fx {
    _tmp: tempfile::TempDir,
    base: PathBuf,
}

impl Fx {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for dir in ["work/bin", "sys", "sys2", "link"] {
            std::fs::create_dir_all(base.join(dir)).unwrap();
        }
        Self { _tmp: tmp, base }
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.base.join(rel)
    }

    fn script(&self, rel: &str, text: &str) -> PathBuf {
        let file = self.at(rel);
        std::fs::write(&file, text).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        file
    }

    /// 執行時留下紀錄的 bash。
    fn bash(&self, rel: &str) -> PathBuf {
        self.script(rel, &format!("#!/bin/sh\necho {rel} >> '{}'\nexec {REAL} \"$@\"\n", self.at("calls").display()))
    }

    fn calls(&self) -> String {
        std::fs::read_to_string(self.at("calls")).unwrap_or_default()
    }

    /// 只搜尋 `path`；`@` 代表暫存目錄。
    fn search(&self, path: &str) -> Search {
        let path = path.replace('@', self.base.to_str().unwrap()).into();
        Search { path, working_dirs: vec![self.at("work")], ..Search::default() }
    }
}

fn chosen(search: &Search) -> PathBuf {
    let choice = search.choose();
    assert_eq!(choice.warnings, Vec::<String>::new());
    choice.shell.path
}

#[test]
fn order_is_configured_login_known_then_path() {
    let fx = Fx::new();
    let [a, b, c, d] = ["sys/mine", "sys2/bash", "sys/known", "sys/bash"].map(|f| fx.bash(f));
    let mut search = fx.search("@/sys");
    assert_eq!(chosen(&search), d);
    search.known = vec![fx.at("missing"), c.clone()];
    assert_eq!(chosen(&search), c);
    search.login = Some("/usr/bin/fish".into());
    assert_eq!(chosen(&search), c, "`SHELL` 不是 bash");
    search.login = Some(b.clone());
    assert_eq!(chosen(&search), b);
    search.configured = Some(("OMMD_SHELL", a.clone()));
    assert_eq!(chosen(&search), a);
}

/// AC-320-03：系統位置沒有 bash 時，也不用工作目錄內的。
#[test]
fn programs_in_the_project_are_never_run() {
    let fx = Fx::new();
    fx.bash("work/bash");
    fx.bash("work/bin/bash");
    symlink(fx.at("work/bin/bash"), fx.at("link/bash")).unwrap();
    symlink(fx.at("work/bin"), fx.at("sys2/dir")).unwrap();
    let path = ".::bin:@/work:@/work/bin:@/work/../work/bin:@/link:@/sys2/dir";
    assert_eq!(fx.search(path).choose(), Choice { shell: Shell::sh(), warnings: vec![NOT_FOUND.into()] });
    assert_eq!(fx.calls(), "");
    let system = fx.bash("sys/bash");
    assert_eq!(chosen(&fx.search(&format!("{path}:@/sys"))), system);
    assert_eq!(fx.calls(), "sys/bash\n");
}

#[test]
fn unusable_candidates_are_skipped() {
    let fx = Fx::new();
    fx.script("sys/bash", "#!/bin/sh\nexit 1\n");
    let good = fx.bash("sys2/bash");
    assert_eq!(chosen(&fx.search("@/sys:@/sys2")), good);
    std::fs::set_permissions(&good, std::fs::Permissions::from_mode(0o644)).unwrap();
    // root 也不能執行沒有執行位元的檔案
    assert_eq!(fx.search("@/sys:@/sys2").choose().shell, Shell::sh());
}

#[test]
fn an_invalid_setting_is_explained_without_its_value() {
    let fx = Fx::new();
    let good = fx.bash("sys/bash");
    symlink(REAL, fx.at("sys/sh")).unwrap();
    let plain = fx.at("plain-file");
    std::fs::write(&plain, "").unwrap();
    let cases = [
        (fx.at("sys/sh"), "not a usable bash"), // POSIX 模式
        (fx.script("zsh", "#!/bin/sh\necho bash=\n"), "not a usable bash"),
        (fx.at("missing"), "no such file"),
        (fx.at("sys"), "no such file"),
        (plain, "not executable"),
        ("bash".into(), "not an absolute path"),
    ];
    for (path, reason) in cases {
        let mut search = fx.search("@/sys");
        search.configured = Some(("CLAUDE_CODE_SHELL", path.clone()));
        let expected = format!("ignoring CLAUDE_CODE_SHELL: {reason}; the Bash tool is using {}", good.display());
        assert_eq!(search.choose().warnings, [expected], "{path:?}");
    }
    let search = Search { configured: Some(("OMMD_SHELL", fx.at("missing"))), ..Search::default() };
    assert_eq!(search.choose().warnings, ["ignoring OMMD_SHELL: no such file; the Bash tool is using sh", NOT_FOUND]);
}

/// 不回應的程式最多多花 1 秒，連同它的子行程一起終止。
#[test]
fn a_silent_program_is_given_up_after_one_second() {
    let fx = Fx::new();
    let good = fx.bash("sys/bash");
    let pid = fx.at("pid");
    let stuck = fx.script("stuck", &format!("#!/bin/sh\nsleep 60 &\necho $! > '{}'\nwait\n", pid.display()));
    let search = Search { configured: Some(("OMMD_SHELL", stuck)), ..fx.search("@/sys") };
    let start = Instant::now();
    let choice = search.choose();
    let took = start.elapsed();
    assert_eq!(choice.shell.path, good);
    assert!(choice.warnings[0].contains("no answer within 1 second"), "{:?}", choice.warnings);
    assert!(took >= Duration::from_secs(1) && took < Duration::from_secs(3), "{took:?}");
    let child = std::fs::read_to_string(pid).unwrap();
    let stat = std::fs::read_to_string(format!("/proc/{}/stat", child.trim())).unwrap_or_default();
    assert!(stat.is_empty() || stat.contains(") Z"), "子行程還在執行：{stat}");
}

fn changes(cmd: &Command) -> BTreeMap<String, Option<OsString>> {
    cmd.get_envs().map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(Into::into))).collect()
}

fn args(cmd: &Command) -> Vec<String> {
    cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect()
}

#[test]
fn every_way_to_run_cleans_the_environment() {
    let fx = Fx::new();
    let script = fx.at("script");
    std::fs::write(&script, "echo hi\n").unwrap();
    for shell in [Shell::bash(REAL.into(), "5".into()), Shell::sh()] {
        let mut wrapped = Command::new("bwrap");
        shell.append_to(&mut wrapped, Path::new("/real/bash"), "echo hi");
        for cmd in [shell.command("echo hi"), wrapped, shell.script(&script)] {
            let env = changes(&cmd);
            for name in crate::env::SENSITIVE_ENV_VARS.iter().chain(&REMOVED) {
                assert_eq!(env.get(*name), Some(&None), "{name}");
            }
            let expected = (shell.kind() == ShellKind::Bash).then(|| Some(OsString::from(REAL)));
            assert_eq!(env.get("SHELL").cloned(), expected);
        }
    }
}

#[test]
fn arguments_for_each_shell() {
    let bash = Shell::bash(REAL.into(), "5".into());
    assert_eq!(args(&bash.command("a b")), ["--noprofile", "--norc", "-c", "a b"]);
    assert_eq!(args(&Shell::sh().command("a b")), ["-c", "a b"]);
    let mut wrapped = Command::new("bwrap");
    bash.append_to(&mut wrapped, Path::new("/real/bash"), "a b");
    assert_eq!(args(&wrapped), ["/real/bash", "--noprofile", "--norc", "-c", "a b"]);
    assert_eq!((bash.describe(), Shell::sh().describe()), ("/bin/bash (bash 5)".into(), "sh (bash not found)".into()));
}

#[test]
fn scripts_follow_their_first_line() {
    let fx = Fx::new();
    let bash = Shell::bash(REAL.into(), "5".into());
    let file = fx.at("script");
    for (line, program) in [
        ("#!/bin/sh", "sh"),
        ("#! /bin/sh -e", "sh"),
        ("#!/usr/bin/env sh", "sh"),
        ("#!/usr/bin/env -S A=1 sh", "sh"),
        ("#!/bin/bash", REAL),
        ("#!/usr/bin/env bash", REAL),
        ("#!/bin/dash", REAL),
        ("echo hi", REAL),
        ("", REAL),
    ] {
        std::fs::write(&file, format!("{line}\necho hi\n")).unwrap();
        assert_eq!(bash.script(&file).get_program(), program, "{line}");
        assert_eq!(Shell::sh().script(&file).get_program(), "sh", "{line}");
    }
}

#[test]
fn variables_project_files_cannot_set() {
    for name in ["BASH_ENV", "ENV", "SHELLOPTS", "BASHOPTS", "POSIXLY_CORRECT", "BASH_COMPAT", "BASH_FUNC_ls%%", "CLAUDE_CODE_SHELL", "OMMD_SHELL"] {
        assert!(is_blocked(name), "{name}");
    }
    for name in ["PATH", "SHELL", "BASH", "MY_ENV", "OMMD_SHELL_X"] {
        assert!(!is_blocked(name), "{name}");
    }
}
