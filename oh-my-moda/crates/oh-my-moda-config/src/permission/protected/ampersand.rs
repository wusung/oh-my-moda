//! dash 沒有 `&>`（D-194）：`a &>f b` 是在背景執行 `a`，再執行 `>f b`。
//!
//! 解析器一律當成重新導向；這裡從解析結果換成 dash 的意思，引號內的 `&>` 不受影響。

use crate::bash_script::{Item, Op, Redirect, Simple};

/// dash 的解讀；沒有 `&>` 時回 `None`。
pub(super) fn split(items: &[Item]) -> Option<Vec<Item>> {
    contains(items).then(|| replaced(items.to_vec()))
}

/// `&>`、`&>>`。
fn ends_command(redirect: &Redirect) -> bool {
    redirect.op.starts_with("&>")
}

fn contains(items: &[Item]) -> bool {
    items.iter().any(|item| match item {
        Item::Command(cmd) => cmd.written.redirects.iter().any(ends_command) || cmd.subs.iter().any(|sub| contains(sub)),
        Item::Group(inner) => contains(inner),
        Item::Op(_) | Item::Open | Item::Brace | Item::Branch | Item::Close | Item::Coproc | Item::Function => false,
    })
}

fn replaced(items: Vec<Item>) -> Vec<Item> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Item::Command(cmd) => command(cmd, &mut out),
            Item::Group(inner) => out.push(Item::Group(replaced(inner))),
            other => out.push(other),
        }
    }
    out
}

/// 每個 `&>` 之前的字詞各成一個背景命令；其他重新導向都留給最後一個。
fn command(mut cmd: Simple, out: &mut Vec<Item>) {
    let mut subs: Vec<Vec<Item>> = std::mem::take(&mut cmd.subs).into_iter().map(replaced).collect();
    let mut words = std::mem::take(&mut cmd.words).into_iter();
    let mut tokens = std::mem::take(&mut cmd.written.words).into_iter();
    let mut used = 0;
    let (ends, mut others): (Vec<_>, Vec<_>) = std::mem::take(&mut cmd.written.redirects).into_iter().partition(ends_command);
    for end in ends {
        let count = end.at.saturating_sub(used);
        used += count;
        let mut before = Simple { words: words.by_ref().take(count).collect(), subs: std::mem::take(&mut subs), ..Simple::default() };
        before.written.words = tokens.by_ref().take(count).collect();
        out.extend([Item::Command(before), Item::Op(Op::Background)]);
    }
    others.iter_mut().for_each(|r| r.at = r.at.saturating_sub(used));
    cmd.words = words.collect();
    cmd.written.words = tokens.collect();
    cmd.written.redirects = others;
    cmd.subs = subs;
    out.push(Item::Command(cmd));
}
