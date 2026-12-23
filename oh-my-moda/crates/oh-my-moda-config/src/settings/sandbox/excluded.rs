//! `sandbox.excludedCommands` 的比對（FR-073-04、AC-073-05）。
//!
//! 命令離開沙箱後沒有任何檔案限制，所以只有看得懂、而且每一段都列入時才成立；其餘留在沙箱。

use crate::bash_script::{parse, Item, Simple, UNKNOWN};
use crate::permission_rules::pattern_matches;

/// 整串命令是否在沙箱外執行。項目可以是程式名稱（`docker`）或 `Bash(...)` 規則的寫法
/// （`docker compose *`）；`*` 代表全部，與整串命令相同也算。
///
/// 複合命令、管線與命令替換的每一段都必須列入。寫入檔案的重新導向、子 shell、
/// `if`／`for` 等控制流程與函式定義一律留在沙箱（比照 Claude Code）。
pub fn is_command_excluded(command: &str, excluded: &[String]) -> bool {
    let command = command.trim();
    if excluded.iter().any(|e| e == "*" || e.trim() == command) {
        return true;
    }
    if excluded.is_empty() {
        return false;
    }
    let (items, parsed) = parse(command);
    parsed.is_ok() && all_excluded(&items, excluded)
}

fn all_excluded(items: &[Item], excluded: &[String]) -> bool {
    let mut any = false;
    items.iter().all(|item| match item {
        Item::Op(_) => true,
        Item::Command(simple) => {
            any = true;
            simple_excluded(simple, excluded)
        }
        Item::Group(_) | Item::Open | Item::Branch | Item::Close | Item::Function => false,
    }) && any
}

fn simple_excluded(simple: &Simple, excluded: &[String]) -> bool {
    let words: Vec<String> = simple.words.iter().map(|w| w.text()).collect();
    let Some(program) = words.first().filter(|p| !p.contains(UNKNOWN)) else { return false };
    let text = words.join(" ");
    simple.writes.is_empty()
        && excluded.iter().map(|e| e.trim()).any(|e| e == program || pattern_matches(e, &text))
        && simple.subs.iter().all(|sub| all_excluded(sub, excluded))
}

#[cfg(test)]
mod tests;
