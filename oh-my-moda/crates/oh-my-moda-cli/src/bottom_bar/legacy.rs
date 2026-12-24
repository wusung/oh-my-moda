//! 終端放不下固定底部區時的逐行輸出（SA-210 之前的樣式）。

use crate::dialogue;
use oh_my_moda_ui::theme::Color;
use std::io::{self, Write};

fn width() -> usize {
    crossterm::terminal::size().map(|(c, _)| c).ok().filter(|c| *c > 0).unwrap_or(80).max(20) as usize
}

fn divider(cols: usize) -> String {
    dialogue::paint(Color::Divider, &"─".repeat(cols), dialogue::depth())
}

/// 空的進度列、上分隔線與輸入列；游標停在提示符後。回傳分隔線的欄數。
pub(super) fn print_prompt(label: &str) -> usize {
    let cols = width();
    print!("\r\x1b[2K\n\r\x1b[2K\n{}\n{label}", divider(cols));
    let _ = io::stdout().flush();
    cols
}

/// 讀到輸入後補印下分隔線與模式列。
pub(super) fn print_status(status: &str) {
    println!("{}\n{status}", divider(width()));
}
