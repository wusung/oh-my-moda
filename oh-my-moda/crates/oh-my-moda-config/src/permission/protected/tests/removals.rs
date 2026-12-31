//! `rm`、`rmdir` 的目標含變數或命令替換（REQ-153 FR-153-26，PM 2026-12-23 補充）。
//!
//! 只驗證判定結果，不執行任何命令。

use super::{run, Fx};
use crate::permission::protected::Hit;
use crate::permission::{classify_tool, Decision, ToolClass};
use crate::permission_rules::RuleDecision;
use crate::settings::PermissionMode::{self, *};
use serde_json::json;

const MODES: [PermissionMode; 7] = [Manual, Accept, AcceptEdits, DontAsk, Plan, Auto, BypassPermissions];

fn unknown(fx: &Fx, commands: &[&str]) {
    for c in commands {
        assert!(matches!(fx.bash(c), Some(Hit::UnknownRemoval(_))), "應為無法判斷：{c} → {:?}", fx.bash(c));
    }
}

fn class(fx: &Fx, command: &str) -> ToolClass {
    classify_tool("bash", &json!({ "command": command }), &fx.at("home/proj"), Some(&fx.at("home")), true)
}

/// 變數後直接接 `/`、`/*`：變數為空時會刪除根目錄的內容。
#[test]
fn slash_or_glob_right_after_a_variable() {
    let fx = Fx::new();
    fx.critical(&[
        "rm -rf \"$D\"/*", "rm -rf $D/", "rm $D/*", "rm -rf ${D}/*", "rm -rf ${D:-x}/*", "rm -rf \"$D\"//", "rm -rf $D/**",
        "rm -rf sub/$D/*", "rm -rf {a,$D}/*", "rmdir $D/", "rm -rf ${D?}/*", "rm -rf $A/${D:?}/*", "rm -rf ${!D}/*",
    ]);
    unknown(&fx, &[
        "rm -rf \"${DIR:?}\"/*", "rm -rf ${D:?}/", "rm -rf ${D:?not set}/*", "rm -rf ${A:?}/${D:?}/*", "rm -rf \"$D/*\"", "rm -rf $D/x",
        "rm -rf $D/x*", "rm -rf $D*",
    ]);
}

#[test]
fn top_level_name_after_a_variable() {
    let fx = Fx::new();
    fx.critical(&[
        "rm -rf \"$TMPDIR/mnt\"", "rm -rf $D/usr", "rm -rf $D/tmp", "rm -rf \"$D\"/Users", "rm -rf $D/ETC/", "rm -rf $A$B/var",
        "rm -rf $D/{x,opt}", "rmdir $D/home",
    ]);
    // REQ-289 f-1 的清單逐項
    for name in [
        "bin", "boot", "dev", "etc", "home", "lib", "lib32", "lib64", "lost+found", "media", "mnt", "nix", "opt", "proc", "root", "run",
        "sbin", "snap", "srv", "sys", "tmp", "usr", "var", "Applications", "Library", "System", "Users", "Volumes", "cores", "private",
    ] {
        fx.critical(&[&format!("rm -rf \"$D/{name}\"")]);
    }
    for name in ["data", "work", "app", "build", "src", "Network"] {
        unknown(&fx, &[&format!("rm -rf \"$D/{name}\"")]);
    }
    unknown(&fx, &["rm -rf $D/usr/x", "rm -rf \"$D/mnt/x\"", "rm -rf $D/build", "rm -rf build/$D/tmp", "rm -rf \"${D:?}/usr\"", "rm -rf x$D/usr", "rm -rf $D/tmpx"]);
}

#[test]
fn command_substitutions() {
    let fx = Fx::new();
    fx.critical(&[
        "rm -rf \"$(ls)\"", "rm -r `ls`", "rm --recursive $(ls)", "rm $(ls) -R", "rm --rec $(a)$(b)", "rm -rf $(pwd)",
        "rm -rf ~/$(cmd)", "rm ~/$(cmd)", "rm -rf /$(cmd)", "rm -rf ./$(cmd)", "rm -rf @/home/$(a)`b`", "rm -rf $D/$(cmd)",
        "rm -rf \"$(pwd)\"/*",
    ]);
    unknown(&fx, &["rm $(ls)", "rm `ls`", "rmdir $(ls)", "rm -rf sub/$(cmd)", "rm -rf $(cmd)/x", "rm -rf ~/$(cmd)/x", "rm -rf $(pwd)/build"]);
}

/// 以列印目錄的命令替換設定的變數；`:?` 不解除，因為變數不是空的。
#[test]
fn variables_holding_a_printed_directory() {
    let fx = Fx::new();
    fx.critical(&[
        "D=$(pwd); rm -rf \"$D\"", "D=$(git rev-parse --show-toplevel); rm -rf \"$D\"", "D=$(pwd); rm -rf \"${D:?}\"",
        "D=$(pwd) && rm -rf \"${D:?}\"/*", "D=`pwd`\nrm -r $D", "export D=\"$(git -C sub rev-parse --show-toplevel)\" && rm -rf $D",
        "D=$(cd sub && pwd); rm -rf $D", "D=$(git rev-parse --show-toplevel 2>/dev/null || pwd); rm -rf $D", "D=$(pwd); rm -rf $D/..",
        "if a; then D=$(pwd); fi; rm -rf $D", "D=$(pwd); a && D=x; rm -rf $D", "D=$(pwd); rmdir $D", "D=$(pwd); (rm -rf $D)",
        "D=$(pwd -P); rm -rf $D/usr", "A=1 D=$(command pwd); rm -rf $D",
    ]);
    unknown(&fx, &[
        "D=$(pwd); rm -rf \"$D/build\"", "D=\"$(pwd)/build\"; rm -rf \"$D\"", "D=$(pwd); D=/srv/x; rm -rf $D", "D=$(ls); rm -rf $D",
        "D=$(basename $(pwd)); rm -rf $D", "D=$(pwd | sed s/a/b/); rm -rf $D", "(D=$(pwd)); rm -rf $D", "D=$(pwd); unset D; rm -rf $D",
        "D=$(pwd); rm -rf $E",
    ]);
}

#[test]
fn positional_parameters() {
    let fx = Fx::new();
    fx.critical(&[
        "rm -rf \"$1\"/*", "rm -rf $*/", "rm -rf ${1}/*", "rm -rf $*/*", "f() { rm -rf \"$1\"/*; }; f", "set -- a; shift; rm -rf $1/*",
        "set -- $X; rm -rf $1/*", "set -- a; rm -rf $2/*", "a && set -- b; rm -rf $1/*", "(set -- a); rm -rf $1/*", "set -e; rm -rf $1/*",
        "set -- a; f() { rm -rf $1/*; }; f", "set -- ''; rm -rf $1/*",
    ]);
    unknown(&fx, &["rm -rf $1", "rm -rf \"${1:?}\"/*", "set -- a; rm -rf \"$1\"/*", "set a b; rm -rf $2/*", "set -- a; rm -rf $*/"]);
    // `Fx::bash` 會把 `@` 換成暫存目錄，這裡直接判定
    let hit = |c: &str| fx.check("bash", json!({ "command": c }));
    assert!(matches!(hit("rm -rf \"$@\"/*"), Some(Hit::CriticalRemoval(_))));
    assert!(matches!(hit("rm -rf $@/"), Some(Hit::CriticalRemoval(_))));
    assert!(matches!(hit("set -- a; rm -rf $@/"), Some(Hit::UnknownRemoval(_))));
}

/// 沒有重新設定的 `$HOME`、`$PWD` 換成實際路徑。
#[test]
fn home_and_pwd_are_resolved() {
    let fx = Fx::new();
    fx.critical(&[
        "rm -rf \"$HOME\"", "rm -rf ${HOME}", "rm -rf $HOME/", "rm -rf $HOME/*", "rm -rf \"${HOME:?}\"/*", "rm -rf $HOME/..", "rm -rf $HOME/proj",
        "rm -rf $PWD", "rm \"$PWD\"/*", "rm -rf ${PWD:?}", "cd sub && rm -rf \"$PWD\"/../*", "cd sub; cd ..; rm -rf $PWD",
        "HOME=/x rm -rf $HOME", "a && HOME=/x; rm -rf $HOME", "(HOME=/x); rm -rf $HOME", "HOME=$(pwd); rm -rf $HOME", "echo HOME; rm -rf $HOME",
        "cd $X && rm -rf $PWD",
    ]);
    fx.protected(&["rm $HOME/.bashrc", "rm -rf \"$PWD/.git\""]);
    fx.ordinary(&["rm -rf $HOME/other/x", "cd sub && rm -rf $PWD", "cd sub && rm -rf \"$PWD\"/*", "rm -rf \"$HOME\"/tmp"]);
    unknown(&fx, &["HOME=/x; rm -rf \"$HOME\"", "export PWD=/x; rm -rf $PWD", "rm -rf $HOME/$D", "rm -rf ${HOME%/*}", "rm -rf $HOMEX"]);
}

/// 多個目標時取最嚴重的結果：關鍵路徑、受保護路徑、無法判斷。
#[test]
fn the_most_severe_target_wins() {
    let fx = Fx::new();
    fx.critical(&["rm -rf \"$D\" /", "rm -rf / \"$D\"", "rm -rf {$D,/}", "rm -rf {.git,$D,~}", "rm -rf .git \"$D\" .", "rm $D; rm -rf ."]);
    fx.protected(&["rm -rf \"$D\" .git", "rm -rf {$D,.git}", "rm -rf .git/$D", "rm -rf $D/.git", "cd .git && rm $D", "rm $D; touch .git/x"]);
}

/// 巢狀命令中的刪除（REQ-289 f-3、AC-289-09；`-c` 腳本屬 D-194）。
#[test]
fn nested_commands() {
    let fx = Fx::new();
    fx.critical(&[
        "(rm -rf ~)", "echo \"$(rm -rf ~)\"", "{ rm -rf ~; }", "echo `rm -rf ~`", "cat <(rm -rf ~)", "f() { rm -rf ~; }; f",
        "if a; then rm -rf ~; fi", "(rm -rf \"$D\"/*)", "echo \"$(rm -rf \"$(pwd)\")\"",
    ]);
    unknown(&fx, &["(rm -rf \"$D\")", "echo \"$(rm -rf \"$D\")\""]);
}

/// REQ 沒有規定、維持從嚴：`cd` 目的地未知時的相對路徑，以及不是變數或命令替換的未知內容。
#[test]
fn still_strict() {
    let fx = Fx::new();
    fx.critical(&["cd $X && rm -rf $D", "cd $X && rm -rf sub/$D", "rm -rf ~root", "rm $'x'", "rm {a..c}", "HOME=/x; rm -rf ~/a"]);
    unknown(&fx, &["cd $X && rm -rf /srv/a/$D"]);
}

/// 無法判斷的目標在每種模式都與沒有 D-135 時（`ToolClass::Other`）相同，但 auto 模式的 allow 規則不能核准，
/// 照沒有規則處理（AC-289-07 f2）；關鍵路徑不能由 allow 核准。
#[test]
fn unknown_targets_follow_the_ordinary_rules() {
    let fx = Fx::new();
    let allow = RuleDecision::Allow("Bash(rm *)".into());
    let rules = [RuleDecision::Unmatched, allow.clone(), RuleDecision::Ask("a".into()), RuleDecision::Deny("d".into())];
    let returned = ["rm -f \"$tmp\"", "rmdir sub/$D", "rm -rf a \"b$D\"", "for d in a; do rm -rf $d; done", "rm -rf \"${DIR:?}\"/*"];
    for command in returned {
        let class = class(&fx, command);
        assert!(matches!(class, ToolClass::Guarded { hit: Hit::UnknownRemoval(_), .. }), "{command} → {class:?}");
        for mode in MODES {
            for rule in &rules {
                for (interactive, fail_closed) in [(true, false), (false, false), (true, true), (false, true)] {
                    let got = run(mode, interactive, &class, rule, fail_closed);
                    let ordinary = if mode == Auto && *rule == allow { &RuleDecision::Unmatched } else { rule };
                    assert_eq!(got, run(mode, interactive, &ToolClass::Other, ordinary, fail_closed), "{mode:?} {rule:?} {command}");
                }
            }
            let approved = if mode == Auto { Decision::Classifier } else { Decision::Allow };
            assert_eq!(run(mode, false, &class, &allow, false), approved, "{mode:?} {command}");
        }
        for mode in [Manual, Accept, AcceptEdits] {
            assert!(matches!(run(mode, true, &class, &RuleDecision::Unmatched, false), Decision::Prompt { .. }), "{mode:?} {command}");
        }
        assert!(matches!(run(DontAsk, true, &class, &RuleDecision::Unmatched, false), Decision::Deny { .. }), "{command}");
    }
    let critical = [
        "rm -rf \"$DIR\"/*", "rm -rf $DIR/", "rm -rf \"$(ls)\"", "rm -rf \"$TMPDIR/mnt\"", "D=$(pwd); rm -rf \"$D\"", "D=$(pwd); rm -rf \"${D:?}\"",
        "rm -rf ~/$(cmd)", "rm -rf \"$1\"/*", "rm -rf \"$HOME\"", "rm -rf \"$PWD\"",
    ];
    for command in critical {
        let class = class(&fx, command);
        for mode in [Manual, Accept, AcceptEdits] {
            assert!(matches!(run(mode, true, &class, &allow, false), Decision::Prompt { .. }), "{mode:?} {command}");
        }
        assert!(matches!(run(DontAsk, true, &class, &allow, false), Decision::Deny { .. }), "{command}");
    }
}
