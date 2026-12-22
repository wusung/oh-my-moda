//! D-134：acceptEdits 依符號連結的實際指向判斷工作目錄範圍（分類＋模式矩陣）。
//! 只做判定、不執行指令；「外部」目標都在測試自己的 tempdir 內。

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use serde_json::json;
use tempfile::TempDir;

use super::{classify_tool, decide, Decision};
use crate::permission_rules::RuleDecision;
use crate::settings::{PermissionMode, PermissionPrompts};

/// `base/proj`（工作目錄）、`base/outside`（外部）、`base/home`。
struct Fx {
    _tmp: TempDir,
    base: PathBuf,
    cwd: PathBuf,
}

impl Fx {
    fn new() -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-d134-").tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for d in ["proj/sub", "proj/real", "outside/deep", "home"] {
            std::fs::create_dir_all(base.join(d)).unwrap();
        }
        std::fs::write(base.join("proj/a.txt"), "A").unwrap();
        std::fs::write(base.join("outside/victim"), "KEEP").unwrap();
        let cwd = base.join("proj");
        let fx = Fx { _tmp: tmp, base, cwd };
        fx.link("../outside", "lnk");
        fx.link("../outside/new", "dl");
        fx
    }
    /// 在工作目錄內建立連結 `name` → `target`。
    fn link(&self, target: impl AsRef<Path>, name: &str) {
        symlink(target, self.cwd.join(name)).unwrap();
    }
    fn mode(&self, mode: PermissionMode, tool: &str, args: serde_json::Value, cwd: &Path) -> Decision {
        let home = self.base.join("home");
        let class = classify_tool(tool, &args, cwd, Some(&home), true);
        decide(mode, PermissionPrompts::User, true, class, &RuleDecision::Unmatched, false, None, "x")
    }
    fn bash(&self, cmd: &str) -> Decision {
        self.mode(PermissionMode::AcceptEdits, "bash", json!({ "command": cmd }), &self.cwd)
    }
    fn write(&self, path: &str) -> Decision {
        self.mode(PermissionMode::AcceptEdits, "write", json!({ "path": path }), &self.cwd)
    }
    fn allows(&self, cmds: &[&str]) {
        for c in cmds {
            assert_eq!(self.bash(c), Decision::Allow, "{c}");
        }
    }
    fn prompts(&self, cmds: &[&str]) {
        for c in cmds {
            let got = self.bash(c);
            assert!(matches!(got, Decision::Prompt { .. }), "{c}: {got:?}");
        }
    }
}

#[test]
fn links_to_outside_need_approval() {
    let fx = Fx::new();
    fx.prompts(&["touch dl", "touch lnk/g", "cp a.txt lnk/victim", "rm lnk/victim", "rm dl", "mkdir -p lnk/x/y"]);
    for p in ["dl", "lnk/f", "lnk/new/deep/f"] {
        assert!(matches!(fx.write(p), Decision::Prompt { .. }), "{p}");
    }
}

#[test]
fn links_inside_stay_allowed() {
    let fx = Fx::new();
    fx.link("real", "in-dir");
    fx.link("a.txt", "in-file");
    fx.link("real/new", "in-dangling");
    fx.allows(&["touch in-dir/x", "touch in-file", "touch in-dangling", "cp a.txt in-dir"]);
    for p in ["in-dir/x", "in-file", "in-dangling"] {
        assert_eq!(fx.write(p), Decision::Allow, "{p}");
    }
}

#[test]
fn chains_dotdot_absolute_and_home_follow_real_target() {
    let fx = Fx::new();
    fx.link("hop2", "hop1");
    fx.link(fx.base.join("outside/deep"), "hop2");
    fx.link("sub/../../outside", "rel");
    let abs = |p: &str| format!("touch {}", fx.cwd.join(p).display());
    fx.prompts(&["touch hop1/x", "touch rel/x", "touch hop1/../x", "touch lnk/../x", &abs("lnk/x"), &abs("hop1/../x")]);
    fx.allows(&[&abs("sub/x"), "touch sub/../x", "touch missing/../x"]);
    // 家目錄內的連結指回工作目錄 → 放行；一般家目錄路徑與 ~user → 核准
    symlink(&fx.cwd, fx.base.join("home/back")).unwrap();
    fx.allows(&["touch ~/back/x"]);
    fx.prompts(&["touch ~/x", "touch ~", "touch ~/back/lnk/x", "touch ~root/x", "touch ~+/x"]);
}

#[test]
fn loops_are_denied_without_prompt() {
    let fx = Fx::new();
    fx.link("l2", "l1");
    fx.link("l1", "l2");
    for c in ["touch l1", "touch l1/x", "touch /etc/x l1", "touch l1 l?2", "cp a.txt l1"] {
        let got = fx.bash(c);
        assert!(matches!(got, Decision::Deny { .. }), "{c}: {got:?}");
    }
    assert!(matches!(fx.write("l1"), Decision::Deny { .. }));
}

#[test]
fn cwd_entered_through_symlink_is_allowed() {
    let fx = Fx::new();
    let via = fx.base.join("via");
    symlink(&fx.cwd, &via).unwrap();
    let mode = PermissionMode::AcceptEdits;
    for c in ["touch x", "mkdir -p n/m", &format!("touch {}", via.join("x").display())] {
        assert_eq!(fx.mode(mode, "bash", json!({ "command": c }), &via), Decision::Allow, "{c}");
    }
    assert_eq!(fx.mode(mode, "write", json!({ "path": "x" }), &via), Decision::Allow);
    let out = fx.mode(mode, "bash", json!({ "command": "touch lnk/x" }), &via);
    assert!(matches!(out, Decision::Prompt { .. }), "{out:?}");
}

#[test]
fn wildcards() {
    let fx = Fx::new();
    fx.allows(&["rm *.log", "rm -f sub/*.log", "rm sub/[ab]?"]);
    fx.prompts(&["touch l?k/g", "touch *.log", "rm */", "rm l?k/victim", "rm lnk/*", "rm lnk/../*", "rm */victim", "cp *.txt sub", "cp a.txt -t s?b"]);
}

#[test]
fn cp_into_existing_directory_checks_final_path() {
    let fx = Fx::new();
    fx.allows(&["cp a.txt sub", "cp -t sub a.txt", "cp a.txt sub/new"]);
    fx.link("../../outside/victim", "sub/a.txt");
    fx.prompts(&[
        "cp a.txt sub",
        "cp a.txt sub/",
        "cp -t sub a.txt",
        "cp -tsub a.txt",
        "cp -vt sub a.txt",
        "cp a.txt --target-directory=sub",
        "cp a.txt --target-directory sub",
        "cp a.txt --target=sub",
        "cp a.txt sub -S bak",
        "cp a.txt sub --sparse always",
        "cp -- a.txt sub",
    ]);
    fx.allows(&["cp a.txt real"]);
}

#[test]
fn recursive_cp_onto_existing_entry_needs_approval() {
    let fx = Fx::new();
    std::fs::create_dir_all(fx.cwd.join("src/d")).unwrap();
    fx.allows(&["cp -r src sub", "cp -a src newdir", "cp -r -t sub src"]);
    std::fs::create_dir_all(fx.cwd.join("sub/src")).unwrap();
    for flag in ["-r", "-R", "-a", "-rf", "-fR", "--recursive", "--archive"] {
        fx.prompts(&[&format!("cp {flag} src sub"), &format!("cp {flag} -t sub src")]);
    }
    fx.prompts(&["cp -r src/. sub", "cp -rT src sub", "cp --parents src/f sub"]);
    fx.allows(&["cp -r src real"]);
}

#[test]
fn option_spellings_do_not_hide_paths() {
    let fx = Fx::new();
    fx.link("../outside", "-d");
    fx.prompts(&["touch -- -d/x", "cp a.txt --target-dir=lnk", "mv -vtlnk a.txt", "ln -st lnk a.txt"]);
}

#[test]
fn other_modes_unchanged() {
    let fx = Fx::new();
    fx.link("l1", "l1");
    for (tool, args) in [("write", json!({ "path": "l1" })), ("bash", json!({ "command": "touch l1" })), ("write", json!({ "path": "dl" }))] {
        let run = |m| fx.mode(m, tool, args.clone(), &fx.cwd);
        assert!(matches!(run(PermissionMode::Manual), Decision::Prompt { .. }));
        assert!(matches!(run(PermissionMode::Plan), Decision::Prompt { .. }));
        assert!(matches!(run(PermissionMode::DontAsk), Decision::Deny { .. }));
        assert_eq!(run(PermissionMode::BypassPermissions), Decision::Allow);
    }
}
