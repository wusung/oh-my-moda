//! L4：固定種子的隨機組合，與修正前的整串比對對照。只判定、不執行。

use super::{judge, matched_before, rules, RuleDecision, ShellKind};

/// 線性同餘亂數；固定種子，結果可重現。
pub(super) struct Dice(pub u64);

impl Dice {
    pub(super) fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % sides
    }

    pub(super) fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.roll(items.len())]
    }
}

/// 組出一個命令，並記下其中會執行的程式。
fn compose(dice: &mut Dice, depth: usize, programs: &mut Vec<&'static str>) -> String {
    if depth == 0 || dice.roll(3) == 0 {
        let program = ["aa", "bb", "cc", "echo", "true"][dice.roll(5)];
        programs.push(program);
        let prefix = dice.pick(&["", "", "", "", "timeout 5 ", "nice -n 1 ", "env ", "sudo ", "CI=1 ", "FOO=1 ", "nohup ", "xargs "]);
        let args = dice.pick(&["", " p", " 'q r'", " \"s; t\"", " $HOME", " $FOO", " p # c", " 2>&1", " > /dev/null", " \\;", " {a,b}", " '&&' u"]);
        return if args.ends_with("# c") { format!("{prefix}{program}{args}\n true") } else { format!("{prefix}{program}{args}") };
    }
    let first = compose(dice, depth - 1, programs);
    match dice.roll(14) {
        0 => format!("({first})"),
        1 => format!("{{ {first}; }}"),
        2 => format!("if true; then {first}; fi"),
        3 => format!("for i in p q; do {first}; done"),
        4 => format!("echo $({first}\n)"),
        5 => format!("! {first}"),
        6 => format!("aa <<'E'\nbb p\nE\n{first}"),
        kind => {
            let second = compose(dice, depth - 1, programs);
            let separator = [" && ", " || ", "; ", " | ", " & ", "\n", " |& "][kind - 7];
            format!("{first}{separator}{second}")
        }
    }
}

/// 分成四個測試平行執行，共 8,000 個命令。
#[test]
fn seed_1() {
    both_shells(20_262_336);
}

#[test]
fn seed_2() {
    both_shells(219);
}

#[test]
fn seed_3() {
    both_shells(153);
}

#[test]
fn seed_4() {
    both_shells(27);
}

fn both_shells(seed: u64) {
    for shell in [ShellKind::Bash, ShellKind::Sh] {
        old_hits_stay_and_every_allowed_program_has_a_rule(shell, seed);
    }
}

fn old_hits_stay_and_every_allowed_program_has_a_rule(shell: ShellKind, seed: u64) {
    const PATTERNS: [&str; 12] =
        ["aa *", "bb *", "cc *", "aa p", "bb", "* p", "aa * bb *", "aa * && *", "timeout *", "echo *", "sudo *", "*; bb *"];
    const FREE: [&str; 2] = ["echo", "true"];
    let mut dice = Dice(seed);
    let (mut allowed, mut tightened, mut old_hits, mut new_hits) = (0, 0, 0, 0);
    for round in 0..2_000 {
        let mut programs = Vec::new();
        let depth = 1 + dice.roll(3);
        let command = compose(&mut dice, depth, &mut programs);
        for pattern in PATTERNS {
            let rule = format!("Bash({pattern})");
            let before = matched_before(&rule, &command);
            let list = rules(&[&rule]);
            let deny = matches!(judge(shell, &[], &[], &list, &command, None).decision, RuleDecision::Deny(_));
            let ask = matches!(judge(shell, &[], &list, &[], &command, None).decision, RuleDecision::Ask(_));
            assert!(deny || !before, "round {round}: deny {rule} 變鬆：{command:?}");
            assert!(ask || !before, "round {round}: ask {rule} 變鬆：{command:?}");
            old_hits += usize::from(before);
            new_hits += usize::from(deny);
        }
        // 每一個會執行的程式都擋得到
        for program in &programs {
            let list = rules(&[&format!("Bash({program} *)")]);
            let decision = judge(shell, &[], &[], &list, &command, None).decision;
            assert!(matches!(decision, RuleDecision::Deny(_)), "round {round}: 漏擋 {program}：{command:?}");
        }
        let granted: Vec<&str> = ["aa", "bb", "cc"].into_iter().filter(|_| dice.roll(3) > 0).collect();
        let allow = rules(&granted.iter().map(|p| format!("Bash({p} *)")).collect::<Vec<_>>().iter().map(String::as_str).collect::<Vec<_>>());
        let before = allow.iter().any(|r| matched_before(r, &command));
        if matches!(judge(shell, &allow, &[], &[], &command, None).decision, RuleDecision::Allow(_)) {
            allowed += 1;
            for program in &programs {
                assert!(granted.contains(program) || FREE.contains(program), "round {round}: {program} 沒有規則：{command:?}");
            }
            for refused in ["$FOO", "$(", "{a,b}", "FOO=", "env ", "sudo "] {
                assert!(!command.contains(refused), "round {round}: {refused} 不應放行：{command:?}");
            }
        } else {
            tightened += usize::from(before);
        }
    }
    println!("random: allow 放行 {allowed}、由放行改為不放行 {tightened}；deny 原命中 {old_hits}、修正後命中 {new_hits}");
    // 兩種結果都要夠多，對照才有意義
    assert!(allowed > 100 && tightened > 100 && old_hits > 100, "{allowed} {tightened} {old_hits}");
}
