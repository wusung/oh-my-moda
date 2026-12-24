//! D-194：不確定是否重新設定的 `HOME`、`PWD`，以及帶重新導向的變數設定。
//!
//! 只驗證判定結果，不執行任何命令。

use super::Fx;
use crate::permission::protected::Hit;

fn all_critical(commands: &[&str]) {
    let fx = Fx::new();
    let missed: Vec<_> = commands.iter().filter(|c| !matches!(fx.bash(c), Some(Hit::CriticalRemoval(_)))).collect();
    assert!(missed.is_empty(), "應為關鍵路徑：{missed:#?}");
}

/// 原值與未知值都要判定，取較嚴的結果。
#[test]
fn home_and_pwd_that_may_have_been_reset() {
    let resets = [
        "{ X=/; @; }", "{ X=/; }; @", "if a; then X=/; fi; @", "if a; then X=/; @; fi", "if a; then b; else X=/; fi; @", "a && X=/; @", "a || X=/; @", "X=/ | a; @",
        "X=/ & @", "X=/ && a & @", "a && { b; { c; X=/; }; }; @", "{ { X=/; }; @; }", "while a; do X=/; done; @", "f() { X=/; }; f; @",
        "case x in a) X=/;; esac; @", "a && export X=/; @", "{ unset X; }; @", "read X; @", "for X in /; do @; done", "eval X=/; @", "printf -v X /; @",
        "X=/ > /missing/x; @", "export X=/ > /missing/x; @",
    ];
    for name in ["HOME", "PWD"] {
        let commands: Vec<String> = resets
            .iter()
            // 未知值：`$X/usr` 在空值時是 /usr；原值：家目錄或 cwd 本身
            .flat_map(|r| ["rm -rf \"$X/usr\"", "rm -rf \"$X\""].map(|rm| r.replace('@', rm).replace('X', name)))
            .collect();
        all_critical(&commands.iter().map(String::as_str).collect::<Vec<_>>());
    }
}

#[test]
fn values_that_were_not_reset_are_kept() {
    let fx = Fx::new();
    fx.ordinary(&[
        "{ a; }; rm -rf \"$HOME/tmp\"", "(HOME=/); rm -rf \"$HOME/tmp\"", "if a; then b; fi; rm -rf \"$PWD/tmp\"", "echo \"$(HOME=/)\"; rm -rf \"$HOME/tmp\"",
        "a && D=x; rm -rf \"$HOME/tmp\"",
    ]);
    for c in ["{ HOME=/; rm -rf \"$HOME/x\"; }", "HOME=/x; rm -rf \"$HOME\"", "HOME=/x; { a; }; rm -rf \"$HOME\""] {
        assert!(matches!(fx.bash(c), Some(Hit::UnknownRemoval(_))), "應為無法判斷：{c} → {:?}", fx.bash(c));
    }
}

/// 重新導向失敗時設定不會執行。
#[test]
fn assignments_with_redirections_are_not_known() {
    all_critical(&[
        "export D=sub > /missing/x; rm -rf \"$D\"/*", "D=sub > /missing/x; rm -rf \"$D\"/*", "export D=sub < /missing/x; rm -rf \"$D\"/*",
        "export D=sub 2>/missing/x; rm -rf \"$D\"/*", "readonly D=sub > /missing/x; rm -rf \"$D\"/*", "set -- a > /missing/x; rm -rf \"$1\"/*",
        "> /missing/x export D=sub; rm -rf \"$D\"/*", "D=sub; D= > /missing/x; rm -rf \"$D\"/*", "export D=sub > /missing/x; sh -c 'rm -rf \"$D\"/*'",
        "D=sub; export D > /missing/x; sh -c 'rm -rf \"$D\"/*'", "sh -c 'export D=sub > /missing/x; rm -rf \"$D\"/*'",
    ]);
    let fx = Fx::new();
    for c in ["export D=sub; rm -rf \"$D\"/*", "D=sub; a > x; rm -rf \"$D\"/*"] {
        assert!(matches!(fx.bash(c), Some(Hit::UnknownRemoval(_))), "{c} → {:?}", fx.bash(c));
    }
}
