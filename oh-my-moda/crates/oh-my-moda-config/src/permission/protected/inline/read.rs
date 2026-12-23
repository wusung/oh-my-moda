//! 內嵌腳本用到的解析方式都集中在這裡；`inline` 的其他部分不依賴解析器有哪幾種讀法。

use super::Text;
use crate::bash_script::{parse, ShellWord, Simple};
use crate::permission::protected::walk::{run, State, Visitor};

/// 命令實際的字詞。
pub(super) fn words(cmd: &Simple) -> Vec<ShellWord> {
    cmd.words.clone()
}

/// 從 `start` 的狀態走訪腳本；沒有完整判定時通知 `visitor`。
pub(super) fn read(visitor: &mut dyn Visitor, text: &Text, start: &State) {
    let (mut items, parsed) = parse(&text.text);
    text.restore(&mut items);
    run(visitor, &items, &mut start.clone());
    if parsed.is_err() {
        visitor.unread(&text.shown(), false);
    }
}
