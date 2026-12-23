//! bash 會再計算一次的引數（D-225，REQ-320 FR-320-09）：算式與陣列索引中的命令替換會執行，
//! 寫在單引號內也一樣。例如 `[[ 'a[$(cmd)]' -eq 0 ]]`、`[ -v 'a[$(cmd)]' ]`、`let 'a[$(cmd)]'`。

use super::segment::base_name;
use crate::bash_script::{is_brace_substitution, Token};

const COMPARISONS: [&str; 6] = ["-eq", "-ne", "-lt", "-le", "-gt", "-ge"];
/// 把引數當成變數名稱、指定或算式的內建命令。
const BUILTINS: [&str; 7] = ["declare", "let", "local", "read", "typeset", "unset", "wait"];

pub(super) fn is_test(name: &str) -> bool {
    matches!(name, "[[" | "[" | "test")
}

/// 會再計算的引數；`words` 從命令名稱開始。
pub(super) fn operands(words: &[Token]) -> Vec<&Token> {
    let Some((name, args)) = words.split_first() else { return Vec::new() };
    let plain = |i: usize| args.get(i).map(|w| w.plain.as_str()).unwrap_or_default();
    let name = base_name(&name.plain);
    if is_test(name) {
        let compared = |i: usize| COMPARISONS.contains(&plain(i));
        let named = |i: usize| matches!(plain(i), "-v" | "-R");
        let evaluated = |i: usize| compared(i + 1) || (i > 0 && (compared(i - 1) || named(i - 1)));
        return (0..args.len()).filter(|i| evaluated(*i)).map(|i| &args[i]).collect();
    }
    if BUILTINS.contains(&name) || (name == "printf" && plain(0).starts_with("-v")) {
        return args.iter().collect();
    }
    Vec::new()
}

/// 文字中是否有命令替換的寫法，不理會引號。
pub(super) fn has_substitution(text: &str) -> bool {
    text.contains("$(") || text.contains('`') || text.match_indices("${").any(|(i, _)| is_brace_substitution(&text[i..]))
}

/// 測試式是否沒有副作用，不需要規則（C22）：沒有展開，算式兩邊都是整數，`-v`、`-R` 後面是單純的名稱。
pub(super) fn is_plain_test(words: &[Token]) -> bool {
    let args = &words[1..];
    let at = |i: usize| args.get(i).map(|w| w.plain.as_str()).unwrap_or_default();
    let holds = |i: usize| match at(i) {
        op if COMPARISONS.contains(&op) => i > 0 && is_integer(at(i - 1)) && is_integer(at(i + 1)),
        "-v" | "-R" => is_name(at(i + 1)),
        _ => true,
    };
    words.iter().all(|w| w.expansions.is_empty()) && (0..args.len()).all(holds)
}

fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

fn is_name(text: &str) -> bool {
    !text.starts_with(|c: char| c.is_ascii_digit()) && !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
