//! 對話框的按鍵讀取：raw mode、丟棄先前的輸入、偵測視窗大小。
//!
//! 執行時還沒有其他 stdin 讀取者，因此直接讀 fd；結束時還原終端機。

use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Key {
    Up,
    Down,
    Enter,
    Cancel,
    Other,
}

pub(super) use platform::Keys;

/// raw mode 的 RAII 標記。
struct Raw;

impl Raw {
    fn enable() -> io::Result<Self> {
        crossterm::terminal::enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        let _ = crossterm::terminal::disable_raw_mode();
    }
}

#[cfg(unix)]
mod platform {
    use super::{Key, Raw};
    use std::collections::VecDeque;
    use std::io;

    const ESC: u8 = 0x1b;
    /// 等待按鍵的間隔；每次逾時由呼叫端檢查視窗大小。
    const TICK_MS: i32 = 150;
    /// ESC 之後等待序列其餘部分的時間。
    const SEQUENCE_MS: i32 = 50;

    pub(in crate::workspace_trust) struct Keys {
        _raw: Raw,
        unread: VecDeque<u8>,
    }

    impl Keys {
        /// 進入 raw mode 並丟棄之前輸入的內容。
        pub(in crate::workspace_trust) fn open() -> io::Result<Self> {
            let raw = Raw::enable()?;
            // SAFETY: 對 stdin 呼叫 tcflush，不涉及記憶體。
            if unsafe { libc::tcflush(libc::STDIN_FILENO, libc::TCIFLUSH) } != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(Self { _raw: raw, unread: VecDeque::new() })
        }

        /// 終端機的 (列數, 欄數)；終端機沒有回報時為 `None`。
        pub(in crate::workspace_trust) fn size(&self) -> Option<(usize, usize)> {
            // SAFETY: winsize 為純資料結構，ioctl 只寫入該結構。
            let mut size: libc::winsize = unsafe { std::mem::zeroed() };
            let ok = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size) } == 0;
            (ok && size.ws_row > 0 && size.ws_col > 0).then_some((size.ws_row.into(), size.ws_col.into()))
        }

        /// 下一個按鍵；`None`＝這段時間沒有輸入。終端機關閉時為錯誤。
        pub(in crate::workspace_trust) fn next(&mut self) -> io::Result<Option<Key>> {
            if self.unread.is_empty() && !self.fill(TICK_MS)? {
                return Ok(None);
            }
            Ok(self.unread.pop_front().map(|b| match b {
                b'\r' | b'\n' => Ok(Key::Enter),
                0x03 | 0x04 => Ok(Key::Cancel),
                ESC => self.escape(),
                _ => Ok(Key::Other),
            }).transpose()?)
        }

        /// ESC 之後：沒有後續＝Esc 鍵；`[`／`O` 開頭＝控制序列，讀到結尾位元組。
        fn escape(&mut self) -> io::Result<Key> {
            if self.unread.is_empty() && !self.fill(SEQUENCE_MS)? {
                return Ok(Key::Cancel);
            }
            match self.unread.front() {
                Some(b'[' | b'O') => self.unread.pop_front(),
                Some(&ESC) => return Ok(Key::Cancel),
                _ => {
                    self.unread.pop_front(); // Alt＋字元
                    return Ok(Key::Other);
                }
            };
            loop {
                if self.unread.is_empty() && !self.fill(SEQUENCE_MS)? {
                    return Ok(Key::Other);
                }
                match self.unread.pop_front() {
                    Some(b'A') => return Ok(Key::Up),
                    Some(b'B') => return Ok(Key::Down),
                    Some(0x40..=0x7e) | None => return Ok(Key::Other),
                    Some(_) => {}
                }
            }
        }

        /// 等待輸入並讀入緩衝；逾時回傳 `false`。
        fn fill(&mut self, timeout_ms: i32) -> io::Result<bool> {
            let mut pfd = libc::pollfd { fd: libc::STDIN_FILENO, events: libc::POLLIN, revents: 0 };
            // SAFETY: pfd 為有效的單一 pollfd。
            if unsafe { libc::poll(&mut pfd, 1, timeout_ms) } <= 0 {
                return Ok(false);
            }
            let mut buf = [0u8; 64];
            // SAFETY: 最多寫入 buf 的長度。
            let n = unsafe { libc::read(libc::STDIN_FILENO, buf.as_mut_ptr().cast(), buf.len()) };
            match n {
                0 => Err(io::ErrorKind::UnexpectedEof.into()),
                n if n < 0 => match io::Error::last_os_error() {
                    e if e.kind() == io::ErrorKind::Interrupted => Ok(false),
                    e => Err(e),
                },
                n => {
                    self.unread.extend(&buf[..n as usize]);
                    Ok(true)
                }
            }
        }
    }
}

#[cfg(not(unix))]
mod platform {
    use super::{Key, Raw};
    use crossterm::event::{poll, read, Event, KeyCode, KeyEventKind, KeyModifiers};
    use std::io;
    use std::time::Duration;

    pub(in crate::workspace_trust) struct Keys {
        _raw: Raw,
    }

    impl Keys {
        pub(in crate::workspace_trust) fn open() -> io::Result<Self> {
            let raw = Raw::enable()?;
            while poll(Duration::ZERO)? {
                read()?;
            }
            Ok(Self { _raw: raw })
        }

        pub(in crate::workspace_trust) fn size(&self) -> Option<(usize, usize)> {
            crossterm::terminal::size().ok().map(|(cols, rows)| (rows.into(), cols.into()))
        }

        pub(in crate::workspace_trust) fn next(&mut self) -> io::Result<Option<Key>> {
            if !poll(Duration::from_millis(150))? {
                return Ok(None);
            }
            let Event::Key(key) = read()? else { return Ok(None) };
            if key.kind == KeyEventKind::Release {
                return Ok(None);
            }
            Ok(Some(match key.code {
                KeyCode::Up => Key::Up,
                KeyCode::Down => Key::Down,
                KeyCode::Enter => Key::Enter,
                KeyCode::Esc => Key::Cancel,
                KeyCode::Char('c' | 'd') if key.modifiers.contains(KeyModifiers::CONTROL) => Key::Cancel,
                _ => Key::Other,
            }))
        }
    }
}
