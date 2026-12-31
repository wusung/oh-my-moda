//! D-135：只呼叫判定函式，不執行任何命令。

use std::os::unix::fs::symlink;

use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::permission::{classify_tool, classify_tool_in, decide};
use crate::permission_rules::RuleDecision;
use crate::settings::PermissionPrompts;

mod commands;
mod environment;
mod groups;
mod indirect;
mod inline;
mod inline_shells;
mod patterns;
#[cfg(target_os = "linux")]
mod real_shell;
mod removals;
mod resets;

/// 大量產生行程的測試與計時的測試不同時執行。
pub(in crate::permission) fn alone() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// `home`、`home/proj`（cwd）；`proj` 內有 `.git`、`sub`（一般檔案）、`conf`（含受保護的 `ommd.json`）。
pub(super) struct Fx {
    _tmp: TempDir,
    base: PathBuf,
    session: Session,
}

impl Fx {
    pub(super) fn new() -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-d135-").tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for d in ["home/proj/.git/hooks", "home/proj/sub/deep", "home/proj/conf", "home/proj/.claude/worktrees/w/src", "home/other", "pad"] {
            std::fs::create_dir_all(base.join(d)).unwrap();
        }
        for f in ["home/proj/a.txt", "home/proj/conf/ommd.json", "home/proj/sub/b.log"] {
            std::fs::write(base.join(f), "").unwrap();
        }
        Fx { _tmp: tmp, base, session: Session::default() }
    }
    pub(super) fn at(&self, rel: &str) -> PathBuf {
        self.base.join(rel)
    }
    fn check(&self, tool: &str, args: serde_json::Value) -> Option<Hit> {
        check(tool, &args, &self.at("home/proj"), Some(&self.at("home")), &self.session)
    }
    pub(super) fn bash(&self, command: &str) -> Option<Hit> {
        self.check("bash", json!({ "command": command.replace('@', self.base.to_str().unwrap()) }))
    }
    fn write(&self, path: &str) -> Option<Hit> {
        self.check("write", json!({ "path": path.replace('@', self.base.to_str().unwrap()) }))
    }
    pub(super) fn protected(&self, commands: &[&str]) {
        for c in commands {
            assert!(matches!(self.bash(c), Some(Hit::ProtectedWrite(_))), "應為受保護路徑：{c} → {:?}", self.bash(c));
        }
    }
    pub(super) fn critical(&self, commands: &[&str]) {
        for c in commands {
            assert!(matches!(self.bash(c), Some(Hit::CriticalRemoval(_))), "應為關鍵路徑：{c} → {:?}", self.bash(c));
        }
    }
    pub(super) fn ordinary(&self, commands: &[&str]) {
        for c in commands {
            assert_eq!(self.bash(c), None, "{c}");
        }
    }
}

/// NotebookEdit 僅檢查 `notebook_path`，`path` 欄位不生效（SA-188）。
#[test]
fn notebookedit_only_uses_notebook_path() {
    let fx = Fx::new();
    let protected = fx.at("home/proj/conf/ommd.json");
    assert!(matches!(
        fx.check("NotebookEdit", json!({ "notebook_path": protected.to_str().unwrap() })),
        Some(Hit::ProtectedWrite(_))
    ));
    assert_eq!(
        fx.check("NotebookEdit", json!({ "path": protected.to_str().unwrap() })),
        None,
        "path 欄位對 NotebookEdit 不應生效"
    );
}

/// 清單逐項：目錄在任一層、檔名在最後一層；大小寫不同也算，相似名稱不算。
#[test]
fn every_listed_name_is_protected() {
    let fx = Fx::new();
    let dirs = [
        ".git", ".config/git", ".vscode", ".idea", ".husky", ".cargo", ".devcontainer", ".yarn", ".mvn", ".claude", ".ommd", ".moda",
    ];
    for dir in dirs {
        for path in [dir.to_string(), format!("{dir}/x"), format!("a/{dir}/b/c"), format!("@/home/other/{dir}/x"), format!("{}/x", dir.to_uppercase())] {
            assert!(fx.write(&path).is_some(), "{path}");
        }
        for path in [format!("{dir}x/y"), format!("x{dir}/y"), format!("{}/y", &dir[1..])] {
            assert_eq!(fx.write(&path), None, "{path}");
        }
    }
    let files = [
        ".gitconfig", ".gitmodules", ".bashrc", ".bash_profile", ".bash_login", ".bash_aliases", ".bash_logout", ".zshrc",
        ".zprofile", ".zshenv", ".zlogin", ".zlogout", ".profile", ".envrc", ".npmrc", ".yarnrc", ".yarnrc.yml", ".pnp.cjs",
        ".pnp.loader.mjs", ".pnpmfile.cjs", "bunfig.toml", ".bunfig.toml", ".bazelrc", ".bazelversion", ".bazeliskrc",
        ".pre-commit-config.yaml", "lefthook.yml", "lefthook.yaml", ".lefthook.yml", ".lefthook.yaml",
        "gradle-wrapper.properties", "maven-wrapper.properties", ".devcontainer.json", ".ripgreprc", "pyrightconfig.json",
        ".mcp.json", ".claude.json", "ommd.json", "ommd.yaml", "ommd.yml", ".ommd.json",
    ];
    assert_eq!((dirs.len() - 1, files.len()), (names::DIRS.len(), names::FILES.len()));
    for file in files {
        for path in [file.to_string(), format!("a/{file}"), format!("~/{file}"), file.to_uppercase()] {
            assert!(fx.write(&path).is_some(), "{path}");
        }
        for path in [format!("{file}.bak"), format!("x{file}"), format!("{file}/x")] {
            assert_eq!(fx.write(&path), None, "{path}");
        }
    }
    for path in [".gitignore", ".gitattributes", "docs/git-notes.txt", "mygit/x", ".config/x", ".config/x/git", "git/config", ".ommd-worktrees/w/x"] {
        assert_eq!(fx.write(path), None, "{path}");
    }
}

#[test]
fn write_tools_are_covered_and_reads_are_not() {
    let fx = Fx::new();
    let hit = |tool: &str, args| fx.check(tool, args).is_some();
    assert!(hit("write", json!({"file_path": ".git/x"})) && hit("edit", json!({"path": ".git/x"})));
    assert!(hit("NotebookEdit", json!({"notebook_path": ".vscode/x.ipynb"})));
    assert!(!hit("read", json!({"path": ".git/x"})) && !hit("grep", json!({"path": ".git"})));
    assert!(!hit("write", json!({})) && !hit("bash", json!({})));
}

/// 要求的路徑與解析符號連結後的路徑，任一命中就算。
#[test]
fn both_sides_of_symlinks_are_checked() {
    let fx = Fx::new();
    symlink(".git/hooks", fx.at("home/proj/h")).unwrap();
    symlink(".git/hooks/new", fx.at("home/proj/dangling")).unwrap();
    std::fs::create_dir_all(fx.at("home/proj/x")).unwrap();
    symlink("../sub", fx.at("home/proj/x/.vscode")).unwrap();
    for path in ["h/p", "dangling", "x/.vscode/f", "sub/../.git/f", "h/../config"] {
        assert!(fx.write(path).is_some(), "{path}");
    }
    assert_eq!(fx.write(".git/../ok"), None);
    fx.protected(&["touch h/p", "echo > dangling", "rm h/p", "cp a.txt h", "touch x/.vscode/f"]);
    symlink("../..", fx.at("home/proj/sub/up")).unwrap();
    symlink("@".replace('@', fx.at("home/proj").to_str().unwrap()), fx.at("home/other/me")).unwrap();
    fx.critical(&["rm -rf sub/up", "rm -rf sub/up/*", "rm -rf ../other/me/*"]);
}

/// 第 7 點的例外各一例，以及用 `..`、符號連結假冒例外的反例。
#[test]
fn session_exceptions_cannot_be_faked() {
    let mut fx = Fx::new();
    let (plans, memory, pad) = (fx.at("home/.moda/plans"), fx.at("home/.claude/projects/k/memory"), fx.at("home/.moda/s1/scratchpad"));
    for d in [&plans, &memory, &pad] {
        std::fs::create_dir_all(d).unwrap();
    }
    let paths = ["~/.moda/plans/s1-2.md", "~/.claude/projects/k/memory/a.md", "~/.moda/s1/scratchpad/.git/x"];
    for path in paths {
        assert!(fx.write(path).is_some(), "沒有提供時不給例外：{path}");
    }
    fx.session = Session { plan: Some((plans, "s1".into())), scratchpad: Some(pad.clone()), memory: Some(memory.clone()), ..Session::default() };
    for path in paths.iter().chain(&[".claude/worktrees/w/src/a"]) {
        assert_eq!(fx.write(path), None, "{path}");
    }
    symlink(fx.at("home/proj/.git"), pad.join("link")).unwrap();
    symlink(fx.at("home/proj/.git/hooks/p"), memory.join("evil.md")).unwrap();
    let fakes = [
        "~/.moda/plans/s2-1.md", "~/.moda/plans/s1-x.md", "~/.moda/plans/s1-1.md/x", "~/.moda/plans/sub/s1-1.md",
        "~/.moda/s1/scratchpad/../x", "~/.moda/s1/scratchpad/link/hooks/p", "~/.moda/s1/scratchpad",
        "~/.claude/projects/k/memory/a.sh", "~/.claude/projects/k/memory/evil.md", "~/.claude/projects/k/memory/../b.md",
        ".claude/worktrees/w/../../settings.json", ".claude/worktrees/x", ".claude/worktrees/w/.git", ".claude/worktrees/w/src/.claude/x",
    ];
    for path in fakes {
        assert!(fx.write(path).is_some(), "{path}");
    }
    // 例外只適用 Write、Edit
    fx.protected(&["touch ~/.moda/plans/s1-2.md", "echo > ~/.claude/projects/k/memory/a.md", "touch .claude/worktrees/w/src/a"]);
}

/// scratchpad 整個被換成連結時不得跟著放行。
#[test]
fn replaced_scratchpad_is_not_exempt() {
    let mut fx = Fx::new();
    symlink(fx.at("home/proj/.git"), fx.at("pad/scratchpad")).unwrap();
    fx.session.scratchpad = Some(fx.at("pad/scratchpad"));
    assert!(fx.write("@/pad/scratchpad/hooks/p").is_some());
}

/// 在 `.claude/worktrees/<名稱>` 內工作時，一般檔案指令不受 `.claude` 這一層影響。
#[test]
fn working_inside_a_worktree_is_ordinary() {
    let fx = Fx::new();
    let cwd = fx.at("home/proj/.claude/worktrees/w");
    let hit = |c: &str| check("bash", &json!({ "command": c }), &cwd, None, &Session::default());
    assert_eq!(hit("touch src/a && rm -rf src && echo > b"), None);
    assert!(hit("touch .git/x").is_some() && hit("touch ../v/x").is_some() && hit("touch ../../settings.json").is_some());
}

#[test]
fn paths_given_at_startup_are_protected() {
    let mut fx = Fx::new();
    std::fs::create_dir_all(fx.at("home/proj/plug/skills")).unwrap();
    symlink("a.txt", fx.at("home/proj/link.json")).unwrap();
    let raw = ["plug", "link.json", "{\"a\":1}", "missing"].map(Path::new);
    fx.session.extra = startup_paths(&raw, &fx.at("home/proj"));
    assert_eq!(fx.session.extra, ["plug", "link.json", "a.txt"].map(|p| fx.at("home/proj").join(p)));
    for path in ["plug/skills/x", "link.json", "a.txt", "PLUG/x"] {
        assert!(fx.write(path).is_some(), "{path}");
    }
    fx.protected(&["rm -rf plug", "echo > a.txt"]);
    assert_eq!(fx.write("plugin/x").or(fx.write("missing")), None);
}

fn run(mode: PermissionMode, interactive: bool, class: &ToolClass, rule: &RuleDecision, fail_closed: bool) -> Decision {
    decide(mode, PermissionPrompts::User, interactive, class.clone(), rule, fail_closed, None, "T")
}

/// 三種模式：allow 不能核准；deny、ask 仍優先；其他模式與修改前相同。
#[test]
fn decisions_by_mode() {
    use PermissionMode::*;
    let fx = Fx::new();
    let (cwd, home) = (fx.at("home/proj"), fx.at("home"));
    let calls = [
        ("write", json!({"path": ".git/hooks/p"}), ".git/hooks/p"),
        ("edit", json!({"path": ".claude/settings.json"}), ".claude/settings.json"),
        ("bash", json!({"command": "touch .git/x"}), ".git/x"),
        ("bash", json!({"command": "echo x > .bashrc"}), ".bashrc"),
        ("bash", json!({"command": "rm -rf ./*"}), "./*"),
        ("bash", json!({"command": "rm -rf \"$X\"/*"}), "$…/*"),
    ];
    let allow = RuleDecision::Allow("r".into());
    for (tool, args, path) in &calls {
        let class = classify_tool(tool, args, &cwd, Some(&home), true);
        assert!(matches!(class, ToolClass::Guarded { .. }), "{args}");
        for rule in [&RuleDecision::Unmatched, &allow] {
            for mode in [Manual, Accept, AcceptEdits] {
                let Decision::Prompt { reason } = run(mode, true, &class, rule, false) else { panic!("{mode:?} {args}") };
                assert!(reason.contains(path) && reason.contains("path"), "{reason}");
                assert!(matches!(run(mode, false, &class, rule, true), Decision::Deny { .. }), "fail-closed {mode:?} {args}");
            }
            assert!(matches!(run(DontAsk, true, &class, rule, false), Decision::Deny { reason } if reason.contains(path)), "{args}");
            // Auto：D-133 由 auto_scope::decision 處理；關鍵路徑刪除詢問，其餘送分類器。
            let auto = run(Auto, true, &class, rule, false);
            match &class {
                ToolClass::Guarded { hit: Hit::CriticalRemoval(_), .. } => assert!(matches!(auto, Decision::Prompt { .. }), "{args}"),
                _ => assert_eq!(auto, Decision::Classifier, "{args}"),
            }
            // BypassPermissions：寫入受保護路徑放行，刪除關鍵路徑詢問（AC-153-13）。
            if matches!(
                class,
                ToolClass::Guarded { hit: Hit::ProtectedWrite(_), .. }
            ) {
                assert_eq!(run(BypassPermissions, true, &class, rule, false), Decision::Allow, "{args}");
            } else {
                assert!(matches!(run(BypassPermissions, true, &class, rule, false), Decision::Prompt { .. }), "{args}");
            }
        }
        // plan：寫入受保護路徑與刪除關鍵路徑皆詢問（AC-153-13）
        assert!(matches!(run(Plan, true, &class, &RuleDecision::Unmatched, false), Decision::Prompt { .. }), "{args}");
        assert!(matches!(run(Plan, true, &class, &allow, false), Decision::Prompt { .. }), "{args}");
        for mode in [Manual, AcceptEdits, Plan, Auto, BypassPermissions, DontAsk] {
            assert!(matches!(run(mode, true, &class, &RuleDecision::Deny("d".into()), false), Decision::Deny { reason } if reason.contains("deny")));
        }
        assert!(matches!(run(Manual, true, &class, &RuleDecision::Ask("a".into()), false), Decision::Prompt { reason } if reason.contains("ask")));
    }
}

/// AC-153-13（D-136）：plan 與 bypassPermissions 的受保護路徑與關鍵路徑判定。
/// 允許規則不得核准受保護路徑或關鍵路徑刪除。
#[test]
fn ac153_13_plan_and_bypass_permissions_protected_paths() {
    use PermissionMode::*;
    let fx = Fx::new();
    let (cwd, home) = (fx.at("home/proj"), fx.at("home"));
    let allow = RuleDecision::Allow("r".into());

    let protected = classify_tool("write", &json!({"path": ".git/hooks/p"}), &cwd, Some(&home), true);
    let critical = classify_tool("bash", &json!({"command": "rm -rf ./*"}), &cwd, Some(&home), true);
    assert!(matches!(protected, ToolClass::Guarded { .. }));
    assert!(matches!(critical, ToolClass::Guarded { .. }));

    for class in [&protected, &critical] {
        for rule in [&RuleDecision::Unmatched, &allow] {
            // plan：寫入受保護路徑與刪除關鍵路徑，皆詢問（allow 不能核准）
            assert!(
                matches!(run(Plan, true, class, rule, false), Decision::Prompt { .. }),
                "plan {class:?} rule={rule:?}"
            );
            // bypassPermissions：受保護路徑放行，關鍵路徑刪除詢問
            let got = run(BypassPermissions, true, class, rule, false);
            if matches!(
                class,
                ToolClass::Guarded {
                    hit: Hit::ProtectedWrite(_),
                    ..
                }
            ) {
                assert_eq!(got, Decision::Allow, "bypass protected write {rule:?}");
            } else {
                assert!(
                    matches!(got, Decision::Prompt { .. }),
                    "bypass critical removal {rule:?}"
                );
            }
        }
    }
}

/// 無法解析的受保護路徑：acceptEdits 與 Manual 都回到詢問（FR-153-32、FR-304-02），不直接拒絕。
#[test]
fn unresolvable_protected_path_still_asks() {
    let fx = Fx::new();
    symlink("loop", fx.at("home/proj/.git/loop")).unwrap();
    let class = classify_tool("write", &json!({"path": ".git/loop"}), &fx.at("home/proj"), None, true);
    assert!(matches!(class, ToolClass::Guarded { unresolvable: true, .. }), "{class:?}");
    assert!(matches!(run(PermissionMode::AcceptEdits, true, &class, &RuleDecision::Unmatched, false), Decision::Prompt { .. }));
    assert!(matches!(run(PermissionMode::Manual, true, &class, &RuleDecision::Unmatched, false), Decision::Prompt { .. }));
}

#[test]
fn session_is_used_by_classification() {
    let mut fx = Fx::new();
    let pad = fx.at("home/.moda/s1/scratchpad");
    std::fs::create_dir_all(&pad).unwrap();
    fx.session.scratchpad = Some(pad);
    let args = json!({ "path": fx.at("home/.moda/s1/scratchpad/x") });
    let cwd = fx.at("home/proj");
    assert!(matches!(classify_tool("write", &args, &cwd, None, true), ToolClass::Guarded { .. }));
    assert!(matches!(classify_tool_in("write", &args, &cwd, None, true, &fx.session), ToolClass::FileEditOutsideWorkingDirs(_)));
    assert_eq!(classify_tool("write", &args, &cwd, None, false), ToolClass::ReadOnly);
}
