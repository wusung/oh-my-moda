//! 按鍵表：一鍵一行。

/// 一個編輯動作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    Left,
    Right,
    Up,
    Down,
    RowStart,
    RowEnd,
    LineStart,
    LineEnd,
    WordLeft,
    WordRight,
    Backspace,
    Delete,
    DeleteBlankWord,
    DeleteWordLeft,
    DeleteWordRight,
    DeleteToRowStart,
    DeleteToRowEnd,
}

const KEYS: &[(&[u8], Edit)] = &[
    (b"\x1b[D", Edit::Left),
    (b"\x1bOD", Edit::Left),
    (b"\x02", Edit::Left),
    (b"\x1b[C", Edit::Right),
    (b"\x1bOC", Edit::Right),
    (b"\x06", Edit::Right),
    (b"\x1b[A", Edit::Up),
    (b"\x1bOA", Edit::Up),
    (b"\x1b[B", Edit::Down),
    (b"\x1bOB", Edit::Down),
    (b"\x1b[H", Edit::RowStart),
    (b"\x1b[1~", Edit::RowStart),
    (b"\x1bOH", Edit::RowStart),
    (b"\x1b[F", Edit::RowEnd),
    (b"\x1b[4~", Edit::RowEnd),
    (b"\x1bOF", Edit::RowEnd),
    (b"\x01", Edit::LineStart),
    (b"\x05", Edit::LineEnd),
    (b"\x1bb", Edit::WordLeft),
    (b"\x1b[1;5D", Edit::WordLeft),
    (b"\x1b[1;3D", Edit::WordLeft),
    (b"\x1bf", Edit::WordRight),
    (b"\x1b[1;5C", Edit::WordRight),
    (b"\x1b[1;3C", Edit::WordRight),
    (b"\x7f", Edit::Backspace),
    (b"\x08", Edit::Backspace),
    (b"\x04", Edit::Delete),
    (b"\x1b[3~", Edit::Delete),
    (b"\x1b[3;5~", Edit::Delete),
    (b"\x17", Edit::DeleteBlankWord),
    (b"\x1b\x7f", Edit::DeleteWordLeft),
    (b"\x1b[127;5u", Edit::DeleteWordLeft),
    (b"\x1bd", Edit::DeleteWordRight),
    (b"\x15", Edit::DeleteToRowStart),
    (b"\x0b", Edit::DeleteToRowEnd),
    (b"\x1b[3;3~", Edit::DeleteToRowEnd),
];

/// `key` 是一個完整的控制字元或控制序列。
pub fn lookup(key: &[u8]) -> Option<Edit> {
    KEYS.iter().find(|(bytes, _)| *bytes == key).map(|&(_, edit)| edit)
}

#[cfg(test)]
mod tests;
