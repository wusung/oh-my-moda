//! 走訪一段命令文字的每一種讀法（D-194）；最外層的命令與 `-c` 腳本共用。
//!
//! `sh` 依系統而定，可能是 dash，也可能是 bash；兩者解讀不同時都要判定。

use super::walk::{run, State, Visitor};
use super::{ampersand, bash_only};
use crate::bash_script::{parse, parse_as, Dialect, Item};

/// 從 `start` 的狀態走訪；`only_bash` 表示確定由 bash 執行。`restore` 在走訪前調整解析結果。
/// 回傳是否全部看得懂。
pub(super) fn visit(visitor: &mut dyn Visitor, text: &str, only_bash: bool, start: &State, restore: &dyn Fn(&mut [Item])) -> bool {
    let (mut items, parsed) = parse(text);
    let mut complete = parsed.is_ok() & bash_only::substitute(&mut items);
    let mut readings = vec![items];
    // dash 把 `$'…'` 當成 `$` 加單引號字串，字串結尾的位置可能不同
    if !only_bash && text.contains("$'") {
        let (items, parsed) = parse_as(text, Dialect::Dash);
        complete &= parsed.is_ok();
        readings.push(items);
    }
    for mut items in readings {
        restore(&mut items);
        let mut start = start.clone();
        start.define(&items);
        run(visitor, &items, &mut start.clone());
        if let Some(split) = ampersand::split(&items).filter(|_| !only_bash) {
            run(visitor, &split, &mut start.clone());
        }
    }
    complete
}
