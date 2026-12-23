//! `sandbox.excludedCommands` 的比對（FR-073-04、AC-073-05）。
//!
//! 命令離開沙箱後沒有任何檔案限制，所以採白名單：[`scan`] 只接受能確定意義的寫法，[`allow`] 排除
//! 會執行其他命令或改寫任意位置的程式；兩者都通過後才比對模式。`*` 也不例外，看不懂的一律留在沙箱。

mod allow;
mod scan;

use crate::bash_script::{readings, Item, Reading, ShellKind};
use crate::permission_rules::pattern_matches;

/// 整串命令是否在沙箱外執行：每一段都要符合某個模式。
///
/// 模式沒有萬用字元時須與該段完全相同（`docker` 不符合 `docker ps`）；`docker *` 帶不帶參數都符合。
/// 空字串與 `Bash(…)` 寫法不符合任何命令。
pub fn is_command_excluded(command: &str, excluded: &[String]) -> bool {
    let patterns: Vec<&str> = excluded.iter().map(|e| e.trim()).filter(|e| !e.is_empty()).collect();
    if patterns.is_empty() || !only_simple_commands(command) {
        return false;
    }
    let listed = |text: &str| patterns.iter().any(|p| pattern_matches(p, text));
    scan::segments(command)
        .is_some_and(|all| all.iter().all(|s| allow::candidates(s).is_some_and(|texts| texts.into_iter().any(listed))))
}

/// 與權限判定用同一個解析器再確認一次結構。逐一列出各種 `Item`：新增種類時須在此決定，不會默默離開沙箱。
/// 有不同讀法的陣列索引（`a[1; b]`）分段位置不確定，留在沙箱。
fn only_simple_commands(command: &str) -> bool {
    let readings = readings(command, ShellKind::Bash);
    let [Reading { items, parsed: Ok(()) }] = readings.as_slice() else { return false };
    items.iter().all(|item| match item {
        Item::Command(_) | Item::Op(_) => true,
        Item::Group(_) | Item::Open | Item::Brace | Item::Coproc | Item::Branch | Item::Close | Item::Function => false,
    })
}

#[cfg(test)]
mod tests;
