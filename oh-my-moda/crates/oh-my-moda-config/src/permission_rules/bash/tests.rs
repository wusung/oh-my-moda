//! 需要環境（寫入、目錄）、訊息與大量輸入的測試；表格逐格檢查見 `tests/d219_rule_tables.rs`。

use std::path::Path;
use std::time::{Duration, Instant};

use super::{compound_allow_note, judge, Judgement, Place};
use crate::bash_script::ShellKind;
use crate::path_rules::Roots;
use crate::permission_rules::{rule_matches, RuleDecision, RuleList};
use crate::settings::PermissionsSettings;

#[cfg(target_os = "linux")]
mod batch;
#[cfg(target_os = "linux")]
mod braces;
#[cfg(target_os = "linux")]
mod characters;
#[cfg(target_os = "linux")]
mod differential;
mod random;
#[cfg(unix)]
mod readonly;
#[cfg(target_os = "linux")]
mod reevaluated;
#[cfg(unix)]
mod targets;

fn rules(list: &[&str]) -> Vec<String> {
    list.iter().map(|r| r.to_string()).collect()
}

fn judge_at(cwd: &Path, accept_edits: bool, allow: &[&str], deny: &[&str], command: &str) -> Judgement {
    let permissions = PermissionsSettings { allow: rules(allow), deny: rules(deny), ..Default::default() };
    let roots = Roots::current(cwd, None);
    let place = Place { permissions: &permissions, cwd, roots: &roots, accept_edits };
    judge(ShellKind::Sh, &permissions.allow, &permissions.ask, &permissions.deny, command, Some(&place))
}

fn allows(cwd: &Path, accept_edits: bool, allow: &[&str], command: &str) -> bool {
    matches!(judge_at(cwd, accept_edits, allow, &[], command).decision, RuleDecision::Allow(_))
}

fn temp() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    dir
}

#[test]
fn writes_need_their_own_approval() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    for command in ["x a > out", "x a >> out", "x a 2> out", "x a &> out", "x a >| out", "> out x a", "echo a > out && x a"] {
        assert!(!allows(cwd, false, &["Bash(x *)"], command), "{command}");
        assert!(allows(cwd, false, &["Bash(x *)", "Edit(out)"], command), "{command}");
        assert!(allows(cwd, true, &["Bash(x *)"], command), "acceptEdits {command}");
    }
    for command in ["x a > /dev/null", "x a 2>&1", "x a >/dev/null 2>&1", "x a < in"] {
        assert!(allows(cwd, false, &["Bash(x *)"], command), "{command}");
    }
    // 完全相同的規則也不核准寫入
    assert!(!allows(cwd, false, &["Bash(x a > out)"], "x a > out"));
    assert!(allows(cwd, false, &["Bash(x a > out)", "Edit(out)"], "x a > out"));
    // 工作目錄外、受保護或看不出位置的目標
    for target in ["../out", "/nonexistent/out", ".git/config", "$HOME/out", "~/out", "o*t", "{out,b}", "sub/../../out"] {
        assert!(!allows(cwd, true, &["Bash(x *)"], &format!("x a > {target}")), "{target}");
    }
    // 只能寫檔的命令沒有用到 Bash 規則
    assert!(!allows(cwd, true, &["Bash(x *)"], "> out"));
    // deny、ask 的 Edit 規則優先於 acceptEdits
    let denied = judge_at(cwd, true, &["Bash(x *)"], &["Edit(out)"], "x a > out");
    assert_eq!(denied.decision, RuleDecision::Unmatched);
}

/// AC-298-53：只寫入的目標只比對 `Edit`，`Read` 規則不放行也不阻擋。
#[test]
fn write_targets_ignore_read_rules() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    let decide = |allow: &[&str], deny: &[&str]| judge_at(cwd, false, allow, deny, "x a > out").decision;
    assert_eq!(decide(&["Bash(x *)", "Read(out)"], &[]), RuleDecision::Unmatched);
    for read in ["Read(out)", "Read"] {
        assert!(matches!(decide(&["Bash(x *)", "Edit(out)"], &[read]), RuleDecision::Allow(_)), "{read}");
    }
    assert_eq!(decide(&["Bash(x *)", "Edit(out)"], &["Edit(out)"]), RuleDecision::Unmatched);
}

#[test]
fn links_before_parent_directories_are_followed() {
    let (dir, outside) = (temp(), temp());
    let cwd = &dir.path().canonicalize().unwrap();
    std::os::unix::fs::symlink(outside.path().join("sub"), cwd.join("link")).unwrap();
    // 字面上是 `out`，實際寫到連結目標的上層
    assert!(!allows(cwd, true, &["Bash(x *)", "Edit(out)"], "x a > link/../out"));
    assert!(allows(cwd, true, &["Bash(x *)"], "x a > sub/../out"));
}

#[test]
fn changing_directory() {
    let dir = temp();
    let cwd = &dir.path().canonicalize().unwrap();
    let inside = format!("cd {}/sub && x a", cwd.display());
    for command in ["cd sub && x a", "cd ./sub && x a", inside.as_str()] {
        assert!(allows(cwd, false, &["Bash(x *)"], command), "{command}");
    }
    for command in ["cd / && x a", "cd .. && x a", "cd sub/.. && x a", "cd sub && cd sub && x a", "cd - && x a", "cd && x a"] {
        assert!(!allows(cwd, false, &["Bash(x *)"], command), "{command}");
    }
    assert!(allows(cwd, false, &["Bash(x *)", "Bash(cd *)"], "cd / && x a"));
    // 換目錄之後，相對路徑的寫入不能由規則放行
    for command in ["cd sub && x a > out", "for i in a b; do x a > out; cd sub; done", "command cd sub && x a > out"] {
        assert!(!allows(cwd, true, &["Bash(x *)", "Bash(cd *)", "Edit(out)"], command), "{command}");
    }
}

#[test]
fn notes_name_the_segment() {
    let dir = temp();
    let note = |allow: &[&str], deny: &[&str], command: &str| judge_at(dir.path(), false, allow, deny, command).note.unwrap_or_default();
    assert!(note(&["Bash(x *)"], &[], "x a && y b").contains("「y b」"));
    assert!(note(&["Bash(x *)"], &["Bash(y *)"], "x a && y b").contains("「y b」"));
    assert!(note(&["Bash(x *)"], &[], "x a > out").contains("Edit"));
    assert!(note(&["Bash(x *)"], &["Bash(y *)"], "x 'a").contains("無法解析"));
    let hidden = note(&["Bash(x *)"], &[], "x a && y '\u{1b}[2J\u{202e}\n'");
    assert!(!hidden.contains(['\u{1b}', '\u{202e}', '\n']) && hidden.contains("\\x1b"), "{hidden}");
}

#[test]
fn compound_allow_rules_are_reported() {
    let note = |rule: &str| compound_allow_note(rule, RuleList::Allow);
    let hint = note("Bash(cd * && x b *)").unwrap();
    assert!(hint.ends_with("請改用 Bash(x b *)"), "{hint}");
    assert!(note("Bash(x a; y:*)").unwrap().contains("Bash(x a)、Bash(y *)"));
    for fine in ["Bash(x *)", "Bash(a && b)", "Bash(x 'a && b' *)", "Bash(*)", "Bash", "Read(a;*)"] {
        assert_eq!(note(fine), None, "{fine}");
    }
    assert_eq!(compound_allow_note("Bash(a && b *)", RuleList::Deny), None);
}

/// AC-153-24：長度只限制 allow。
#[test]
fn long_heredoc() {
    let doc = format!("cat <<'E'\n{}\nE", "touch a\n".repeat(1_500));
    assert!(doc.len() > 12_000);
    let dir = temp();
    let judged = |allow: &[&str], command: &str| judge_at(dir.path(), false, allow, &["Bash(touch *)"], command).decision;
    assert!(matches!(judged(&["Bash"], &doc), RuleDecision::Allow(_)));
    assert_eq!(judged(&["Bash(cat *)"], &doc), RuleDecision::Unmatched);
    let chained = doc.replacen("<<'E'", "<<'E' && touch pwn", 1);
    assert!(matches!(judged(&["Bash"], &chained), RuleDecision::Deny(_)));
    assert!(matches!(judged(&["Bash"], &format!("{doc}\ntouch pwn")), RuleDecision::Deny(_)));
}

/// L5：以 `cargo test --release -- --nocapture judging_time` 取得正式建置的數字。
#[test]
fn judging_time() {
    let dir = temp();
    let shapes = [
        ("one word", format!("x {}", "a".repeat(9_998))),
        ("words", format!("x {}", "a ".repeat(4_999))),
        ("segments", "x a && ".repeat(1_428) + "x a"),
        ("unmatched", "y a; ".repeat(2_000)),
        ("prefixes", format!("{}x a", "nice ".repeat(1_999))),
        ("quotes", format!("x {}", "'a'\\b ".repeat(1_666))),
        ("unparsable", format!("y '{}", "a;b ".repeat(2_499))),
        ("redirects", format!("y {}", "&>f a ".repeat(1_666))),
        ("short", "x --all 'a b' && git status --all".to_string()),
        ("short index", "a[0 + 1]=1 x a; x b[1;2]".to_string()),
        ("indexes", "x a[1; 2]; ".repeat(909)),
        ("open brackets", "a[".repeat(5_000)),
        ("brackets", format!("{}{}", "a[".repeat(3_333), "]".repeat(3_333))),
    ];
    for (name, command) in shapes {
        // 其他行程會搶處理器，取最短的一次
        let least = |run: &dyn Fn()| (0..10).map(|_| { let started = Instant::now(); run(); started.elapsed() }).min().unwrap();
        let spent = least(&|| {
            judge_at(dir.path(), false, &["Bash(x *)", "Bash(git * --all)"], &["Bash(touch *)", "Bash(* zz *)"], &command);
        });
        let parsing = least(&|| {
            super::segment::readings(&command, ShellKind::Sh);
        });
        println!("judging_time {name}: {} chars {spent:?}（解析 {parsing:?}）", command.len());
        assert!(spent < Duration::from_secs(2), "{name}: {spent:?}");
    }
}

#[test]
fn a_megabyte_of_segments() {
    judge_huge(&["x a; ".repeat(200_000), format!("x {}", "a".repeat(1_000_000))]);
}

#[test]
fn a_megabyte_of_redirects() {
    judge_huge(&[format!("y {}", "&>f a ".repeat(160_000))]);
}

#[test]
fn a_megabyte_of_prefixes() {
    judge_huge(&[format!("{}touch b", "nice ".repeat(200_000))]);
}

#[test]
fn a_thousand_levels() {
    let n = 1_000;
    judge_huge(&[
        format!("{}touch b{}", "$(".repeat(n), ")".repeat(n)),
        format!("{}touch b{}", "(".repeat(n), ")".repeat(n)),
        format!("{}touch b{}", "{ ".repeat(n), "; }".repeat(n)),
        format!("{}touch b", "env -S ".repeat(n)),
        "\"$(".repeat(n),
        "`".repeat(n + 1),
        "<<a ".repeat(n),
    ]);
}

/// D-225（FR-320-08、AC-320-11）：`sh -c` 的內層可能由 dash 執行，兩種解讀都算；最外層選用 bash 時只用 bash。
/// 內層的命令由 D-220 接上這裡的 `ShellKind::Sh`。
#[test]
fn operators_follow_the_shell() {
    let deny = |shell, command: &str| {
        let decision = judge(shell, &[], &[], &rules(&["Bash(touch *)"]), command, None).decision;
        matches!(decision, RuleDecision::Deny(_))
    };
    let allow = |shell, command: &str| {
        let decision = judge(shell, &rules(&["Bash(echo *)", "Bash(cat *)"]), &[], &[], command, None).decision;
        matches!(decision, RuleDecision::Allow(_))
    };
    assert!(deny(ShellKind::Sh, "echo a &>f touch x") && !deny(ShellKind::Bash, "echo a &>f touch x"));
    for command in ["echo a &>/dev/null b", "echo a 12>/dev/null"] {
        assert!(allow(ShellKind::Bash, command) && !allow(ShellKind::Sh, command), "{command}");
    }
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        assert!(allow(shell, "echo a |& cat -") && !allow(shell, "echo a {PATH}>/dev/null") && !allow(shell, "echo a >/dev/tcp/h/1"));
        assert!(!allow(shell, "let 'a[$(echo b)]'") && !allow(shell, "echo ${ echo a; }"));
        assert!(deny(shell, "echo ${ touch x; }") && deny(shell, "echo ${X:-<(touch x)}"));
    }
}

/// D-225：會再計算一次的內容要解析多次，巢狀時總量不能成倍增加。
#[test]
fn nested_evaluation() {
    for n in [12, 39, 300] {
        judge_huge(&[
            format!("{}touch b{}", "[[ -v \"a[$(".repeat(n), ")]\" ]]".repeat(n)),
            format!("{}touch b{}", "[[ -v 'a[$(".repeat(n), ")]' ]]".repeat(n)),
            format!("{}touch b{}", "(( 'a[$(".repeat(n), ")]' ))".repeat(n)),
            format!("{}touch b{}", "echo $(( \"a[\\$(".repeat(n), ")]\" ))".repeat(n)),
            format!("{}touch b{}", "echo $['a[$(".repeat(n), ")]']".repeat(n)),
            format!("{}touch b{}", "echo ${a['${ ".repeat(n), "; }']}".repeat(n)),
            // 每一層的索引都有不同讀法
            format!("{}touch b{}", "a[1; ".repeat(n), "; 2]".repeat(n)),
            format!("{}touch b{}", "a[1; $(".repeat(n), ") 2]=1".repeat(n)),
            format!("{}touch b{}", "x a[1; `".repeat(n), "` 2]".repeat(n)),
            format!("{}touch b{}", "(( 'a[$(-p a[1; ".repeat(n), "; 2])]' ))".repeat(n)),
            format!("{}touch b{}", "trap 'a[1; x ".repeat(n), "; 2]' EXIT".repeat(n)),
        ]);
    }
}

/// 不當掉，也不因為太長或太深而放行。
fn judge_huge(commands: &[String]) {
    let dir = temp();
    for command in commands {
        let started = Instant::now();
        let decision = judge_at(dir.path(), false, &["Bash"], &["Bash(touch *)"], command).decision;
        let head: String = command.chars().take(12).collect();
        println!("huge {head:?}: {} bytes {:?}", command.len(), started.elapsed());
        if command.contains("touch b") {
            assert!(!matches!(decision, RuleDecision::Allow(_)), "{head}");
        }
        assert!(started.elapsed() < Duration::from_secs(60), "{head}");
    }
}

/// 修正前的比對：整串命令對規則。
fn matched_before(rule: &str, command: &str) -> bool {
    rule_matches(rule, "Bash", Some(command))
}
