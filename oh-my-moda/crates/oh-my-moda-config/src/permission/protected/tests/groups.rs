//! D-193：大括號群組、`coproc` 與背景命令內的變更不一定影響後面的命令。
//!
//! 只驗證判定結果，不執行任何命令。

use super::Fx;
use crate::permission::protected::Hit;

/// 一次列出全部不符的例子。
fn all_critical(commands: &[&str]) {
    let fx = Fx::new();
    let missed: Vec<_> = commands.iter().filter(|c| !matches!(fx.bash(c), Some(Hit::CriticalRemoval(_)))).collect();
    assert!(missed.is_empty(), "應為關鍵路徑：{missed:#?}");
}

#[test]
fn values_set_inside_braces_are_not_known() {
    all_critical(&[
        "a && { b; D=sub; }; rm -rf \"$D\"/*", "a || { b; D=sub; }; rm -rf \"$D\"/*", "{ D=sub; } | cat; rm -rf \"$D\"/*",
        "{ D=sub; } & rm -rf \"$D\"/*", "a && {\nD=sub\n}\nrm -rf \"$D\"/*", "a && { { b; }; D=sub; }; rm -rf \"$D\"/*",
        "a && { b; { c; D=sub; }; }; rm -rf \"$D\"/*", "a && { b; export D=sub; }; rm -rf \"$D\"/*", "a && ! { b; D=sub; }; rm -rf \"$D\"/*",
        "a && time { b; D=sub; }; rm -rf \"$D\"/*", "a && time -p { b; D=sub; }; rm -rf \"$D\"/*", "time if a; then D=sub; fi; rm -rf \"$D\"/*",
        "a && { b; set -- x; }; rm -rf \"$1\"/*",
    ]);
}

#[test]
fn values_changed_inside_braces_are_forgotten() {
    all_critical(&[
        "D=sub; a && { b; D=; }; rm -rf \"$D\"/*", "D=sub; { D=; }; rm -rf \"$D\"/*", "D=sub; a && { b; unset D; }; rm -rf \"$D\"/*",
        "D=sub; a && { b; { c; D=; }; }; rm -rf \"$D\"/*", "set -- x; a && { b; set --; }; rm -rf \"$1\"/*",
        "set -- x; a && { b; shift; }; rm -rf \"$1\"/*", "f() { D=; }; D=sub; f; rm -rf \"$D\"/*", "function f { D=; }; D=sub; f; rm -rf \"$D\"/*",
    ]);
}

/// `coproc` 在子 shell 執行；結束時還會移除同名的變數。
#[test]
fn coproc_runs_in_a_subshell() {
    all_critical(&[
        "coproc D=sub; rm -rf \"$D\"/*", "coproc { D=sub; }; rm -rf \"$D\"/*", "coproc N { a; D=sub; }; rm -rf \"$D\"/*",
        "D=sub; coproc D { a; }; rm -rf \"$D\"/*", "COPROC=sub; coproc a; rm -rf \"$COPROC\"/*", "coproc cd sub; rm -rf .",
        "coproc { cd sub; }; rm -rf .", "coproc N { a; cd sub; }; rm -rf .", "coproc rm -rf .", "coproc N { rm -rf .; }", "coproc (rm -rf .)",
    ]);
    Fx::new().protected(&["coproc a > .bashrc", "coproc { touch .git/x; }"]);
}

/// 整串 `… &` 都在子 shell 執行，不只最後一個命令。
#[test]
fn lists_in_the_background_change_nothing() {
    all_critical(&[
        "D=sub && a & rm -rf \"$D\"/*", "D=sub && { a; b; } & rm -rf \"$D\"/*", "set -- x && a & rm -rf \"$1\"/*", "{ D=sub && a & rm -rf \"$D\"/*; }",
        "cd sub && { a; b; } & rm -rf .", "cd sub && if a; then b; fi & rm -rf .", "cd sub; (cd .. && a & cd deep; rm -rf ../..)",
        "HOME=/srv/a && a & rm -rf \"$HOME\"",
    ]);
}

#[test]
fn directories_changed_inside_braces_may_not_apply() {
    all_critical(&[
        "a && { b; cd sub; }; rm -rf .", "a || { b; cd sub; }; rm -rf .", "{ cd sub; } | cat; rm -rf .", "{ cd sub; } & rm -rf .",
        "a && { b; { c; cd sub; }; }; rm -rf .", "a && time { b; cd sub; }; rm -rf .", "a && { b; cd sub; }; rm -rf *", "time { rm -rf .; }",
    ]);
}

/// `case` 的樣式可以是 `}`、`fi`，不會結束外層。
#[test]
fn case_patterns_do_not_close_groups() {
    all_critical(&[
        "case x in a) b;; }) D=sub;; esac; rm -rf \"$D\"/*", "case x in a) b;; fi) D=sub;; esac; rm -rf \"$D\"/*",
        "case x in a) b;; }|c) cd sub;; esac; rm -rf .",
    ]);
}

/// 沒有受到影響的寫法維持原本的判定。
#[test]
fn unaffected_commands_stay_ordinary() {
    let fx = Fx::new();
    for c in [
        "D=sub; { rm -rf \"$D\"/*; }", "D=sub; { a; }; rm -rf \"$D\"/*", "D=sub; a && { b; E=x; }; rm -rf \"$D\"/*", "D=sub; a & rm -rf \"$D\"/*",
        "D=sub; { a; } | cat; rm -rf \"$D\"/*", "{ a; b; }; D=sub; rm -rf \"$D\"/*", "if a; then { b; }; fi; D=sub; rm -rf \"$D\"/*",
        "case x in a) b;; esac; D=sub; rm -rf \"$D\"/*", "D=sub && a | b; rm -rf \"$D\"/*",
    ] {
        assert!(matches!(fx.bash(c), Some(Hit::UnknownRemoval(_))), "應為無法判斷：{c} → {:?}", fx.bash(c));
    }
    fx.ordinary(&[
        "{ cd sub; rm -rf .; }", "a && { cd sub && rm -rf .; }", "{ cd sub; }; rm -rf x", "{ cd sub; } & rm -rf x", "coproc a; rm -rf x",
        "cd sub && { a; rm -rf .; }", "time { a; }; rm -rf x", "echo } { coproc; rm -rf x", "cd sub; a & rm -rf .",
    ]);
}
