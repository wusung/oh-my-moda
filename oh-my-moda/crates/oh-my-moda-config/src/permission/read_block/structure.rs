//! 寫法本身無法檢查的部分（REQ-172「其他命令與寫法」表）；之後結果不同時只改這裡。

use super::Construct;
use crate::bash_script::{Heading, Item, Simple};
use crate::permission::protected::command::{base_name, skip_assignments};

pub(super) fn check(items: &[Item]) -> Option<Construct> {
    let mut changes = 0;
    walk(items, &mut changes).or((changes > 1).then_some(Construct::MultipleCd))
}

/// `changes` 累計 `cd`、`pushd` 的次數。
fn walk(items: &[Item], changes: &mut usize) -> Option<Construct> {
    items.iter().find_map(|item| match item {
        Item::Group(inner) if is_arithmetic(inner) => Some(Construct::Group),
        Item::Group(_) | Item::Coproc => Some(Construct::Subshell),
        Item::Brace | Item::Function => Some(Construct::Group),
        Item::Command(cmd) => command(cmd, changes),
        Item::Op(_) | Item::Open | Item::Branch | Item::Close => None,
    })
}

/// `(( … ))`：解析為只含一個沒有字詞的命令。
fn is_arithmetic(items: &[Item]) -> bool {
    matches!(items, [Item::Command(cmd)] if cmd.words.is_empty() && cmd.reads.is_empty() && cmd.writes.is_empty())
}

fn command(cmd: &Simple, changes: &mut usize) -> Option<Construct> {
    let words = skip_assignments(&cmd.words);
    let name = words.first().map(|w| base_name(&w.text()));
    match name.as_deref() {
        Some("cd" | "pushd") => *changes += 1,
        // 讀進變數的內容之後怎麼用無法得知
        Some("read" | "mapfile" | "readarray") if !cmd.reads.is_empty() => return Some(Construct::Variable),
        _ => {}
    }
    if cmd.subs.is_empty() {
        return None;
    }
    // 命令替換只有整個指派給變數時才檢查內容
    let assignment = words.is_empty() && !cmd.words.is_empty() && !matches!(cmd.written.heading, Some(Heading::For(_)));
    if !assignment {
        let quoted = cmd.written.words.iter().any(|t| t.raw.starts_with('"') && (t.raw.contains("$(") || t.raw.contains('`')));
        return Some(if quoted { Construct::Quoted } else { Construct::Nested });
    }
    cmd.subs.iter().find_map(|sub| walk(sub, changes))
}
