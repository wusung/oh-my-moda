//! 以字元片段隨機組成命令（D-225 修正輪 5）：解析器與 shell 對邊界的讀法不同時，後面的命令會被當成文字。
//!
//! 標準答案只有真正的 shell：`mm` 執行了，deny `Bash(mm *)` 就必須命中，或判定為看不懂。

use super::batch::{has, Batch};
use super::differential::may_define_a_function;
use super::random::Dice;
use super::{judge, rules, RuleDecision};
use crate::bash_script::ShellKind;
use crate::permission::protected::visited;

/// 片段、對應的結尾，以及出現的比重。
const PIECES: [(&str, &str, usize); 46] = [
    ("'", "'", 6),
    ("\"", "\"", 6),
    ("`", "`", 2),
    ("\\", "", 3),
    ("$", "", 1),
    ("{", "}", 1),
    ("}", "", 3),
    ("(", ")", 1),
    (")", "", 2),
    ("${X:-", "}", 4),
    ("${X#", "}", 2),
    ("${X/", "}", 2),
    ("$(", ")", 2),
    ("$((", "))", 2),
    ("((", "))", 1),
    ("[[", " ]]", 1),
    ("]]", "", 1),
    ("[", "]", 1),
    ("]", "", 1),
    ("$'", "'", 2),
    ("$\"", "\"", 1),
    ("#", "", 2),
    (";", "", 2),
    ("&", "", 1),
    ("|", "", 1),
    ("<<E", "\nE\n", 2),
    ("<<'E'", "\nE\n", 2),
    ("<<<", "", 1),
    ("<(", ")", 1),
    ("\n", "", 3),
    (" ", "", 4),
    ("E", "", 1),
    ("a", "", 2),
    ("x=", "", 1),
    ("eval ", "", 1),
    ("case a in a)", "\nesac", 1),
    ("esac", "", 1),
    ("mm", "", 3),
    ("\nE\n", "", 1),
    ("a[", "]", 1),
    ("${ ", ";}", 1),
    ("$[", "]", 1),
    ("${X", "}", 1),
    ("; mm\n", "", 2),
    ("$'\\x24(mm)'", "", 1),
    ("$'a[\\x24(mm)]'", "", 1),
];

struct Writer(Dice);

impl Writer {
    fn weighted(&mut self, from: &[usize]) -> usize {
        let total: usize = from.iter().map(|i| PIECES[*i].2).sum();
        let mut left = self.0.roll(total);
        for i in from {
            if left < PIECES[*i].2 {
                return *i;
            }
            left -= PIECES[*i].2;
        }
        from[0]
    }

    /// 一半完全隨機；另一半只用少數幾種片段，大多補上結尾，並在結尾之後放 `mm`，讓命令較常能執行。
    fn command(&mut self) -> String {
        let all: Vec<usize> = (0..PIECES.len()).collect();
        if self.0.roll(3) == 0 {
            return (0..5 + self.0.roll(21)).map(|_| PIECES[self.weighted(&all)].0).collect();
        }
        let few: Vec<usize> = (0..3 + self.0.roll(5)).map(|_| self.weighted(&all)).collect();
        let mut open = Vec::new();
        let mut out = self.0.pick(&["", "a ", "a \"", "a ", "a \"${X:-", "a <<E\n"]).to_string();
        match out.as_str() {
            "a \"" => open.push("\""),
            "a \"${X:-" => open.extend(["\"", "}"]),
            "a <<E\n" => open.push("\nE\n"),
            _ => {}
        }
        self.pieces(&mut out, &few, &mut open);
        let closers = self.close(&mut out, &mut open);
        out += self.0.pick(&["\n", "\n", ";", "; ", "|", "&", " ", ""]);
        out += "mm";
        out += self.0.pick(&["\n", "\n", ";", "; ", " ", "", "#"]);
        match self.0.roll(4) {
            0 => {}
            // 解析器若多讀了開頭，這裡讓它也能正常結束
            1 | 2 => out += &closers,
            _ => {
                self.pieces(&mut out, &few, &mut open);
                self.close(&mut out, &mut open);
            }
        }
        out
    }

    fn pieces(&mut self, out: &mut String, few: &[usize], open: &mut Vec<&'static str>) {
        for _ in 0..1 + self.0.roll(8) {
            let (piece, closer, _) = PIECES[few[self.0.roll(few.len())]];
            out.push_str(piece);
            if open.last() == Some(&piece) {
                open.pop();
            } else if !closer.is_empty() && (open.last() != Some(&"'") || self.0.roll(4) == 0) {
                open.push(closer);
            }
        }
    }

    fn close(&mut self, out: &mut String, open: &mut Vec<&'static str>) -> String {
        let mut closers = String::new();
        while let Some(closer) = open.pop() {
            if self.0.roll(8) > 0 {
                closers += closer;
            }
        }
        out.push_str(&closers);
        closers
    }

    /// `${…}` 的位置 × 運算子 × 內容。
    fn braced(&mut self) -> String {
        const OPERATORS: [&str; 24] =
            [":-", "-", ":=", "=", ":+", "+", ":?", "?", "#", "##", "%", "%%", "/", "//", "/#", "/%", "^", "^^", ",", ",,", ":", "@", "[", "!"];
        const INSIDE: [&str; 23] = [
            "'", "'", "'", "\"", "\"", "\"", "}", "}", "\\'", "\\\"", "\\}", "\\", "a", " ", "$(mm)", "`mm`", "/", "{", "${X:-", "$'", "#", "$'\\x24(mm)'",
            "$'a[\\x24(mm)]'",
        ];
        let name = self.0.pick(&["X", "X", "X", "Y", "1", "@"]);
        let operator = self.0.pick(&OPERATORS);
        let mut inside = String::new();
        for _ in 0..1 + self.0.roll(6) {
            inside += self.0.pick(&INSIDE);
        }
        let whole = format!("${{{name}{operator}{inside}}}");
        let ends = ["}", "'}", "\"}", "'\"'}", "'", "\"", "", "'}'"];
        let (after, tail) = (self.0.pick(&["\n", ";", "; ", " & "]), self.0.pick(&ends));
        let last = self.0.pick(&["", "", " # '", " # \"", "\n'", "\n\""]);
        match self.0.roll(7) {
            0 | 1 => format!("a \"{whole}\"{after}mm{after}a \"{tail}\"{last}"),
            2 => format!("a \"{whole}\"\nmm\n{tail}\"{last}"),
            3 => format!("a <<E\n{whole}\nE\nmm\na <<E\n{tail}\nE\n{last}"),
            4 => format!("a {whole}{after}mm{after}a {tail}{last}"),
            5 => format!("a \"$(a \"{whole}\"{after}mm{after}a \"{tail}\")\"{last}"),
            _ => format!("a $(({whole})){after}mm{after}a {tail}{last}"),
        }
    }
}

/// 擴充樣式與兩個字元以上的 here-doc 分隔字（修正輪 6）；第 6 次退回的兩例都由這些片段組成。
fn extended(writer: &mut Writer) -> String {
    const PATTERN: [&str; 24] =
        ["@(", "!(", "?(", "*(", "+(", ")", ")", ")", "|", "#", " #", " ", "\n", ";", "; mm\n", "\nmm\n", "a", "'", "\"", "$(mm)", "`mm`", "[", "]", "${X:-"];
    const BODY: [&str; 20] = [
        "EOF", "EO", "F", "\\\n", "\\\n", "\n", "\n", "\nEOF\n", "\nEO\\\nF\n", "# ", "\\", "mm", "\nmm\n", "a", " ", "\t", "'", "$(mm)", "`mm`", "${X:-",
    ];
    let dice = &mut writer.0;
    let mut mixed = |items: &[&'static str], most: usize| (0..1 + dice.roll(most)).map(|_| dice.pick(items)).collect::<String>();
    let (pattern, body, rest) = (mixed(&PATTERN, 9), mixed(&BODY, 9), mixed(&BODY, 5));
    let on = writer.0.pick(&["shopt -s extglob\n", "shopt -s extglob\n", "shopt -s extglob; ", "shopt -u extglob\n", ""]);
    let (delimiter, end) = [("<<EOF", "EOF"), ("<<EOF", "EOF"), ("<<-EOF", "\tEOF"), ("<<'EOF'", "EOF"), ("<<\"EOF\"", "EOF"), ("<<\\EOF", "EOF"), ("<<E\\\nOF", "EOF")][writer.0.roll(7)];
    let after = writer.0.pick(&["\n", ";", "; ", " & ", " | "]);
    match writer.0.roll(8) {
        0..=2 => format!("{on}a {pattern}{after}mm\n{}", writer.0.pick(&["", ")", "'", "\n)"])),
        3 => format!("{on}[[ a == {pattern} ]]{after}mm\n{}", writer.0.pick(&["", ")", " ]]"])),
        4 => format!("{on}case a in {pattern}) a;; esac{after}mm\n"),
        5 | 6 => format!("a {delimiter}\n{body}\n{end}\nmm\n{rest}"),
        _ => format!("{on}a {delimiter} {pattern}\n{body}\n{end}\n{rest}"),
    }
}

/// `$x mm`、`${x}mm`、`mm$x` 在 `x` 是空的時候會執行 `mm`，`${x:-mm}`、`<()mm` 也是；沒有擋下的是已知限制（Claude Code 也不擋，見 `docs/usage.md`）。
/// 把這些 `mm` 換成別的名稱；剩下的 `mm` 若仍執行，就是真的漏擋。
///
/// 其餘在字詞結尾的 `mm` 改成 `mm&&ww`：`${x:-⏎mm⏎}` 的值不會再切成兩個命令，所以不會執行。
fn without_values(command: &str) -> String {
    let command = &command.replace("\\\n", "");
    let mut out = String::with_capacity(command.len());
    let mut from = 0;
    for (at, _) in command.match_indices("mm") {
        out.push_str(&command[from..at]);
        let ends = command[at + 2..].chars().next().is_none_or(|c| " \n;|&)<>".contains(c));
        out.push_str(if joins_a_value(command, at) { "ww" } else if ends { "mm&&ww " } else { "mm" });
        from = at + 2;
    }
    out + &command[from..]
}

fn joins_a_value(command: &str, at: usize) -> bool {
    let after = command[at..].trim_start_matches('m').trim_start_matches(['\'', '"', '\\']);
    let before = command[..at].trim_end_matches([' ', '\'', '"', '\\']);
    let word = before.rsplit([' ', '\n', ';', '|', '&', '(', '"']).next().unwrap_or_default();
    let variable = word.contains('$') && word.ends_with(|c: char| c.is_ascii_alphanumeric());
    let substituted = (before.ends_with(')') && !before.ends_with("in a)")) || (before.ends_with('`') && before.matches('`').count() % 2 == 0);
    after.starts_with(['$', '`']) || after.starts_with("<(") || before.ends_with([':', '-']) || before.ends_with('}') || variable || substituted
}

/// `shell` 執行了 `mm` 而 deny 沒有發現的命令。`OMMD_TEST_CHARACTERS` 是命令數，`OMMD_TEST_SEED` 是另一組種子。
fn compare(shell: &[&str], kinds: &[ShellKind], seed: u64, rounds: usize, write: impl Fn(&mut Writer) -> String) {
    let number = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    let rounds = number("OMMD_TEST_CHARACTERS").map_or(rounds, |n| n as usize);
    let seed = seed.wrapping_add(number("OMMD_TEST_SEED").unwrap_or(0).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    if !has(shell[0]) {
        return;
    }
    let batch = Batch::new();
    let mut writer = Writer(Dice(seed));
    let denied = rules(&["Bash(mm *)"]);
    // 反方向：只有 `mm` 沒有規則時，執行 `mm` 的命令不得放行
    let granted = rules(&["Bash(a *)", "Bash(shopt *)", "Bash(E *)", "Bash(ww *)"]);
    let allows = |command: &str, kind: ShellKind| matches!(judge(kind, &granted, &[], &[], command, None).decision, RuleDecision::Allow(_));
    let (mut allowed, mut freed) = (0, Vec::new());
    let (mut ran, mut unclear, mut excess, mut wrong) = (0, 0, 0, Vec::new());
    let caught = |command: &str, kind: ShellKind| visited(command, kind).iter().any(|name| name == "mm");
    // 漏擋只可能是沒有擋下的命令；只執行這些，可以多試幾倍
    let misses_only = std::env::var_os("OMMD_TEST_MISSES").is_some();
    let decide = |command: &str, kind: ShellKind| judge(kind, &[], &[], &denied, command, None).decision;
    let suspect = |c: &str| kinds.iter().any(|kind| !matches!(decide(c, *kind), RuleDecision::Deny(_)) || !caught(c, *kind) || allows(c, *kind));
    let mut left = rounds;
    while left > 0 {
        let commands = (0..left.min(500)).map(|_| write(&mut writer)).filter(|c| batch.isolated || !may_define_a_function(c));
        let commands: Vec<String> = commands.filter(|c| !misses_only || suspect(c)).collect();
        left -= left.min(500);
        for (command, executed) in commands.iter().zip(batch.run(shell, &commands)) {
            for kind in kinds {
                if allows(command, *kind) {
                    allowed += 1;
                    if executed {
                        freed.push(format!("{kind:?} {command:?}"));
                    }
                }
                match (executed, decide(command, *kind)) {
                    (true, RuleDecision::Deny(_)) => ran += 1,
                    (true, RuleDecision::Ask(_)) => unclear += 1,
                    (true, _) => wrong.push((*kind, "deny", command.clone())),
                    (false, RuleDecision::Deny(_)) => excess += 1,
                    _ => {}
                }
                if executed && !caught(command, *kind) {
                    wrong.push((*kind, "受保護路徑", command.clone()));
                }
            }
        }
    }
    freed.sort_by_key(String::len);
    assert!(freed.is_empty(), "{} 個不該放行，最短的幾個：\n{}", freed.len(), freed[..freed.len().min(40)].join("\n"));
    let found = wrong.len();
    // 兩次分別是 `X` 沒有值與有值
    wrong.retain(|(_, _, command)| {
        let real = batch.run(shell, &[without_values(command), without_values(command)]).contains(&true);
        if misses_only && !real {
            println!("已知限制 {command:?}");
        }
        real
    });
    let later = found - wrong.len();
    let mut wrong: Vec<String> = wrong.into_iter().map(|(kind, what, command)| format!("{kind:?} {what} {command:?}")).collect();
    println!("{shell:?} {seed}: {rounds} 個命令，執行後擋下 {ran}、看不懂 {unclear}、已知限制 {later}、沒有執行也擋下 {excess}、放行 {allowed}、漏擋 {}", wrong.len());
    wrong.sort_by_key(String::len);
    assert!(wrong.is_empty(), "{} 個漏擋，最短的幾個：\n{}", wrong.len(), wrong[..wrong.len().min(40)].join("\n"));
    assert!(misses_only || ran + unclear > rounds / 100, "執行的命令太少：{ran} {unclear}");
}

pub(super) const BASH: [&str; 3] = ["/bin/bash", "--noprofile", "--norc"];
pub(super) const POSIX: [&str; 4] = ["/bin/bash", "--noprofile", "--norc", "--posix"];
pub(super) const DASH: [&str; 1] = ["/bin/dash"];
const ROUNDS: usize = 1_000;

#[test]
fn bash_agrees_on_random_characters() {
    compare(&BASH, &[ShellKind::Bash, ShellKind::Sh], 5, ROUNDS, Writer::command);
}

#[test]
fn posix_bash_agrees_on_random_characters() {
    compare(&POSIX, &[ShellKind::Bash, ShellKind::Sh], 6, ROUNDS, Writer::command);
}

#[test]
fn dash_agrees_on_random_characters() {
    compare(&DASH, &[ShellKind::Sh], 7, ROUNDS, Writer::command);
}

#[test]
fn bash_agrees_on_braces() {
    compare(&BASH, &[ShellKind::Bash, ShellKind::Sh], 8, ROUNDS, Writer::braced);
}

#[test]
fn posix_bash_agrees_on_braces() {
    compare(&POSIX, &[ShellKind::Bash, ShellKind::Sh], 9, ROUNDS, Writer::braced);
}

#[test]
fn dash_agrees_on_braces() {
    compare(&DASH, &[ShellKind::Sh], 10, ROUNDS, Writer::braced);
}

#[test]
fn bash_agrees_on_extended_patterns_and_long_delimiters() {
    compare(&BASH, &[ShellKind::Bash, ShellKind::Sh], 11, ROUNDS, extended);
}

#[test]
fn posix_bash_agrees_on_extended_patterns_and_long_delimiters() {
    compare(&POSIX, &[ShellKind::Bash, ShellKind::Sh], 12, ROUNDS, extended);
}

#[test]
fn dash_agrees_on_extended_patterns_and_long_delimiters() {
    compare(&DASH, &[ShellKind::Sh], 13, ROUNDS, extended);
}
