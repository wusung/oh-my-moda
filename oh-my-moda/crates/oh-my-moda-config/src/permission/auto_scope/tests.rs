//! REQ-289 AC-289-07 c～f 的判定部分；只呼叫判定函式，不執行任何命令。

use std::os::unix::fs::symlink;
use std::path::PathBuf;

use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::permission::{classify_tool, decide};
use crate::permission_rules::RuleDecision;
use crate::settings::{PermissionMode, PermissionPrompts};

/// `base/home`、`base/home/proj`（cwd）、`base/out`；連結見 [`Fx::new`]。
struct Fx {
    _tmp: TempDir,
    base: PathBuf,
}

#[derive(Debug, PartialEq)]
enum Got {
    Runs,
    Classifier,
    Asks,
    Refused,
}
use Got::*;

impl Fx {
    fn new() -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-d133-").tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for dir in ["home/proj/.git/hooks", "home/proj/sub", "out"] {
            std::fs::create_dir_all(base.join(dir)).unwrap();
        }
        for file in ["a.txt", "c.txt", "d.txt", "sub/b.txt"] {
            std::fs::write(base.join("home/proj").join(file), "hi").unwrap();
        }
        for (target, name) in [("../../out", "lnk"), (".git", "glnk"), ("../../out/new", "dl"), ("sub", "in"), ("loop", "loop")] {
            symlink(target, base.join("home/proj").join(name)).unwrap();
        }
        Fx { _tmp: tmp, base }
    }

    fn class(&self, tool: &str, args: Value) -> ToolClass {
        let (cwd, home) = (self.base.join("home/proj"), self.base.join("home"));
        let class = classify_tool(tool, &args, &cwd, Some(&home), true);
        refine(class, tool, &args, &cwd, Some(&home), ShellKind::Bash)
    }

    fn run(&self, tool: &str, args: Value, allowed: bool) -> Got {
        let rule = if allowed { RuleDecision::Allow("r".into()) } else { RuleDecision::Unmatched };
        let class = self.class(tool, args);
        match decide(PermissionMode::Auto, PermissionPrompts::User, true, class, &rule, false, None, "x") {
            Decision::Allow => Runs,
            Decision::Classifier => Classifier,
            Decision::Prompt { .. } => Asks,
            Decision::Deny { .. } => Refused,
            other => panic!("{other:?}"),
        }
    }

    /// 沒有規則、有命中的 allow 規則時的結果；`@` 換成 `base`。
    fn bash(&self, command: &str, expected: (Got, Got)) {
        let args = json!({ "command": command.replace('@', self.base.to_str().unwrap()) });
        assert_eq!((self.run("bash", args.clone(), false), self.run("bash", args, true)), expected, "{command}");
    }

    fn write(&self, path: &str, expected: (Got, Got)) {
        let args = json!({ "path": path.replace('@', self.base.to_str().unwrap()) });
        for tool in ["write", "edit"] {
            assert_eq!((self.run(tool, args.clone(), false), self.run(tool, args.clone(), true)), expected, "{tool} {path}");
        }
    }
}

/// c1～c3、c5。
#[test]
fn protected_paths_go_to_the_classifier() {
    let fx = Fx::new();
    for path in [".git/hooks/p", ".claude/settings.json", ".ommd/settings.json", ".moda/x", ".mcp.json", "ommd.json"] {
        fx.write(path, (Classifier, Classifier));
    }
    for command in ["touch .git/hooks/q", "echo x > .git/z"] {
        fx.bash(command, (Classifier, Classifier));
    }
    for path in ["git-notes.txt", "docs/.gitignore"] {
        fx.write(path, (Runs, Runs));
    }
}

/// d1～d5，以及無法解析的路徑。
#[test]
fn symbolic_links_are_never_approved_by_rules() {
    let fx = Fx::new();
    for path in ["lnk/f", "glnk/hooks/r", "dl", "@/home/proj/lnk/f"] {
        fx.write(path, (Asks, Asks));
    }
    let commands = [
        "touch lnk/g", "touch dl", "mkdir lnk/d", "cp a.txt lnk/a", "mv a.txt lnk/a", "ln -s a.txt lnk/l", "rm lnk/x", "echo x > lnk/f",
        "echo x > glnk/z", "cd lnk && touch g", "touch t && touch lnk/g", "timeout 5 touch lnk/g", "bash -c 'touch lnk/g'",
    ];
    for command in commands {
        fx.bash(command, (Asks, Asks));
    }
    fx.write("in/f", (Runs, Runs));
    fx.bash("touch in/f", (Runs, Runs));
    fx.write("loop/f", (Refused, Refused));
    fx.bash("touch loop/f", (Refused, Refused));
}

/// e2～e5。
#[test]
fn edits_and_file_commands_inside_the_working_directory() {
    let fx = Fx::new();
    fx.write("new.txt", (Runs, Runs));
    fx.write("@/out/f", (Classifier, Runs)); // 工作目錄外的一般路徑可由 allow 規則核准
    for command in ["mkdir n1", "mkdir -p n1/n2", "touch t1", "cp a.txt a2.txt", "rm c.txt", "rm -rf sub", "sed -i 's/hi*/yo/' d.txt", "rmdir sub"] {
        fx.bash(command, (Runs, Runs));
    }
    for command in ["mv a.txt z.txt", "ln -s a.txt l1", "cp -r sub sub2", "cp -a sub sub2", "cp --recursive sub sub2", "touch -c t1", "rm *.txt"] {
        fx.bash(command, (Classifier, Runs));
    }
    fx.bash("chmod 600 a.txt", (Classifier, Runs));
}

/// b9、f2：Bash 的 allow 規則不核准工作目錄外的檔案指令，也不核准無法得知的目標。
#[test]
fn rules_do_not_approve_file_commands_outside() {
    let fx = Fx::new();
    let commands = [
        "touch @/out/g", "mkdir @/out/d", "cp a.txt @/out/a", "mv a.txt @/out/a", "ln -s a.txt @/out/l", "timeout 5 touch @/out/g",
        "touch t && touch @/out/g", "touch \"$X\"/g", "rm -rf \"$TEST_DIR\"/x",
    ];
    for command in commands {
        fx.bash(command, (Classifier, Classifier));
    }
}

/// f1：互動時詢問；非互動時由呼叫端拒絕（與其他模式相同）。
#[test]
fn critical_removals_ask() {
    let fx = Fx::new();
    for command in ["rm -rf @/home/proj", "rm -rf ./*", "rm -rf @/home"] {
        fx.bash(command, (Asks, Asks));
    }
}

/// notebookedit 僅看 `notebook_path`，`path` 欄位被忽略（SA-188）。
#[test]
fn notebookedit_uses_notebook_path_not_path() {
    let fx = Fx::new();
    let outside = fx.base.join("out").join("n.ipynb");
    // notebook_path 在 cwd 外 → Classifier（allow 規則不能核准）
    assert_eq!(
        fx.run("NotebookEdit", json!({ "notebook_path": outside.to_str().unwrap() }), false),
        Classifier
    );
    // notebook_path 在 cwd 內 → Runs
    assert_eq!(
        fx.run("NotebookEdit", json!({ "notebook_path": "n.ipynb" }), false),
        Runs
    );
    // 只有 `path` 欄位（沒有 notebook_path）不走 refine，cwd 內 → Runs
    assert_eq!(
        fx.run("NotebookEdit", json!({ "path": "a.txt" }), false),
        Runs
    );
}

/// write/edit 僅看 path，忽略 notebook_path（SA-188 修正）：path 在工作目錄外 → Classifier，
/// 與只有 path 欄位時相同，即使 notebook_path 指向工作目錄內。
#[test]
fn edit_ignores_notebook_path() {
    let fx = Fx::new();
    let outside = fx.base.join("out").join("x.txt");
    let inside = fx.base.join("home/proj").join("n.ipynb");
    assert_eq!(
        fx.run("edit", json!({ "path": outside.to_str().unwrap(), "notebook_path": inside.to_str().unwrap() }), false),
        Classifier
    );
    assert_eq!(
        fx.run("edit", json!({ "path": outside.to_str().unwrap() }), false),
        Classifier
    );
}

/// e1、b8：唯讀與免權限工具直接執行；啟動子代理與 `SendMessage` 送分類器。
#[test]
fn permission_free_tools() {
    let fx = Fx::new();
    let (cwd, out) = (fx.base.join("home/proj"), fx.base.join("out/x"));
    let run = |tool: &str, args: Value| {
        let class = refine(classify_tool(tool, &args, &cwd, None, false), tool, &args, &cwd, None, ShellKind::Bash);
        decide(PermissionMode::Auto, PermissionPrompts::User, false, class, &RuleDecision::Unmatched, false, None, "x")
    };
    for tool in ["read", "grep", "todowrite", "list_subagents", "EnterPlanMode"] {
        assert_eq!(run(tool, json!({"path": out})), Decision::Allow, "{tool}");
    }
    for tool in ["Agent", "create_subagent", "sendmessage"] {
        assert_eq!(run(tool, json!({})), Decision::Classifier, "{tool}");
    }
}
