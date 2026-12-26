//! D-220：`tee`、`<` 存取的檔案（FR-153-35）與 acceptEdits 的檔案命令（FR-153-36）。

use super::{allows, judge_at, temp, RuleDecision};

#[test]
fn tee_writes_inside_the_working_directory() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    let list = ["Bash(tee *)", "Bash(x *)"];
    for command in ["x a | tee o.txt", "x a | tee -a sub/o.txt b", "x a | tee -- -o", "x a | tee", "x a | tee -p --append o", "x a | timeout 5 tee o", "x a | tee /dev/null"] {
        assert!(allows(cwd, false, &list, command), "{command}");
    }
    let absolute = format!("x a | tee {}/o", cwd.display());
    assert!(allows(cwd, false, &list, &absolute), "{absolute}");
    for target in ["../o", "/nonexistent/o", ".git/hooks/x", "~/o", "$F", "o*", "ok ../o", "-a ../o", "-- ../o", "{o,../o}", "sub/../../o"] {
        let command = format!("x a | tee {target}");
        for accept in [false, true] {
            assert!(!allows(cwd, accept, &list, &command), "{command}");
        }
        // 規則含 `*` 就不是完全相同
        assert!(command.contains('*') || allows(cwd, false, &[&format!("Bash({command})")], &command), "完全相同：{command}");
    }
    assert!(!allows(cwd, false, &list, "cd sub && x a | tee o"), "先執行 cd");
    // `Edit` 規則可以核准工作目錄外的檔案，也可以擋下目錄內的
    assert!(allows(cwd, false, &["Bash(tee *)", "Bash(x *)", "Edit(//nonexistent/**)"], "x a | tee /nonexistent/o"));
    assert_eq!(judge_at(cwd, true, &list, &["Edit(o)"], "x a | tee o").decision, RuleDecision::Unmatched);
}

#[test]
fn reads_outside_the_working_directory_need_a_rule() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    for command in ["x a < f", "x a < sub/f", "x a < /dev/null", "x a <<< w", "x a <&0"] {
        assert!(allows(cwd, false, &["Bash(x *)"], command), "{command}");
    }
    for command in ["x a < ../f", "x a < /etc/hostname", "x a < ~/f", "x a < $F", "x a < f*", "cd sub && x a < f", "x a < sub/../../f"] {
        assert!(!allows(cwd, true, &["Bash(x *)"], command), "{command}");
    }
    assert!(allows(cwd, false, &["Bash(x *)", "Read(//etc/**)"], "x a < /etc/hostname"));
    assert_eq!(judge_at(cwd, false, &["Bash(x *)"], &["Read(f)"], "x a < f").decision, RuleDecision::Unmatched);
}

/// AC-153-22。
#[test]
fn accept_edits_judges_each_segment() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    for command in ["touch a && touch b", "mkdir d; touch d/f", "touch a && echo ok", "touch a | true", "cp a b && rm b", "touch a > log", "ln -s a b"] {
        assert!(allows(cwd, true, &[], command), "{command}");
        assert!(!allows(cwd, false, &[], command), "只在 acceptEdits：{command}");
    }
    assert!(allows(cwd, true, &["Bash(x *)"], "touch a; x b"));
    for command in ["touch a; other", "touch a && touch ../b", "cd sub && touch a", "touch a && cd sub && touch b", "touch a && $x", "touch $x && touch b", "(touch a; other)"] {
        assert!(!allows(cwd, true, &[], command), "{command}");
    }
    // 沒有檔案命令時不改變結果
    for command in ["echo a", "echo a && true", "> out"] {
        assert_eq!(judge_at(cwd, true, &[], &[], command).decision, RuleDecision::Unmatched, "{command}");
    }
    let denied = judge_at(cwd, true, &[], &["Bash(touch *)"], "mkdir a && touch b");
    assert!(matches!(denied.decision, RuleDecision::Deny(_)));
}

/// 前面的命令搬來連結之後，後面的路徑可能指到工作目錄外；判定時還看不到。
#[test]
fn moved_links_are_not_followed_silently() {
    let (dir, outside) = (temp(), temp());
    let cwd = &dir.path().canonicalize().unwrap();
    std::fs::create_dir(cwd.join("d")).unwrap();
    std::os::unix::fs::symlink(outside.path(), cwd.join("d/link")).unwrap();
    for command in ["mv d e && touch e/link/f", "cp -r d e && touch e/link/f", "cp -r d e && x a > e/link/f", "mv d e && x a | tee e/link/f", "ln -s d e; touch e/link/f"] {
        assert!(!allows(cwd, true, &["Bash(x *)", "Bash(tee *)"], command), "{command}");
    }
    let all = ["Bash(x *)", "Bash(cat *)", "Bash(tee *)", "Bash(mv *)", "Bash(ln *)", "Bash(timeout *)"];
    // `<` 讀取；由規則放行的 `mv` 也一樣
    for command in ["mv d e && cat < e/link/f", "ln -s d e; cat < e/link/f", "timeout 5 mv d e && cat < e/link/f"] {
        assert!(!allows(cwd, true, &["Bash(cat *)"], command), "{command}");
        assert!(!allows(cwd, true, &all, command), "{command}");
        assert!(!allows(cwd, false, &all, command), "{command}");
    }
    for command in ["mv d e && touch e/link/f", "mv d e && x a > e/link/f", "mv d e && x a | tee e/link/f", "A=1 mv d e && touch e/link/f"] {
        assert!(!allows(cwd, true, &all, command), "{command}");
    }
    // 迴圈、背景與管線：寫在後面的 `mv` 可能先執行
    let after = [
        "for i in 1 2; do touch e/link/f; mv d e; done", "for i in 1 2; do x a > e/link/f; mv d e; done", "for i in 1 2; do cat < e/link/f; mv d e; done",
        "while x a; do touch e/link/f; ln -s d e; done", "touch e/link/f & mv d e", "cat < e/link/f | mv d e", "for i in 1 2; do x a | tee e/link/f; mv d e; done",
        "for i in 1 2; do touch e/link/f; timeout 5 mv d e; done", "cat e/link/f | mv d e",
    ];
    for command in after {
        assert!(!allows(cwd, true, &["Bash(x *)"], command), "{command}");
        if !command.starts_with("cat e") {
            assert!(!allows(cwd, true, &all, command), "{command}");
        }
    }
    // 不受影響的寫法
    for command in ["mv d e", "touch a && mv a b", "mv a b > log", "touch a && mv a b && x a", "for i in 1 2; do touch a; done"] {
        assert!(allows(cwd, true, &["Bash(x *)"], command), "{command}");
    }
    for command in ["mv a b && x a", "cat < a && mv a b", "for i in 1 2; do mv a b; x a; done"] {
        assert!(allows(cwd, false, &all, command), "{command}");
    }
    let edits = ["Bash(x *)", "Bash(mv *)", "Bash(cat *)", "Edit(out)", "Read(in)"];
    assert!(allows(cwd, false, &edits, "mv a b && x a > out && cat < in"), "有規則核准的路徑");
}
