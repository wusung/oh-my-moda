//! D-020: interactive line input that survives invalid UTF-8.
//!
//! Without IUTF8 the kernel line discipline erases one byte per backspace, so
//! erasing a multi-byte character leaves a broken sequence and `read_line`
//! fails with "stream did not contain valid UTF-8". The interactive session
//! must not exit on that: on a TTY the line is discarded with a warning. A
//! non-TTY stdin (piped input) keeps the explicit error and exit 1.

use std::io::{self, BufRead, Write};

/// One raw line read from a `BufRead`.
#[derive(Debug, PartialEq, Eq)]
pub enum RawLine {
    /// End of input (zero bytes read).
    Eof,
    /// A valid UTF-8 line, newline included when present.
    Text(String),
    /// The line was not valid UTF-8; carries the lossy rendering.
    InvalidUtf8(String),
}

/// Read up to and including `\n` as bytes, then decode. Invalid UTF-8 is
/// reported as `RawLine::InvalidUtf8` instead of an I/O error.
pub fn read_raw_line<R: BufRead>(reader: &mut R) -> io::Result<RawLine> {
    let mut buf = Vec::new();
    if reader.read_until(b'\n', &mut buf)? == 0 {
        return Ok(RawLine::Eof);
    }
    Ok(decode_line(buf))
}

/// SA-118：先取 turn 期間 Esc 監看器保留的預先輸入（`stdin_gate` pending），
/// 不足一行時再從 `reader` 讀完，確保 turn 中打的字不遺失、順序不變。
pub fn read_raw_line_with_pending<R: BufRead>(reader: &mut R) -> io::Result<RawLine> {
    let (mut buf, complete) = oh_my_moda_ui::stdin_gate::take_pending_line();
    if !complete {
        reader.read_until(b'\n', &mut buf)?;
    }
    if buf.is_empty() {
        return Ok(RawLine::Eof);
    }
    Ok(decode_line(buf))
}

/// REQ-091（SA-110 Redo）：讀完一行後可否再續讀 fd 併入同一批（貼上爆發偵測）。
/// turn 期間打的字（pending）在時間上早於 fd 上的資料；pending 還有位元組時
/// 續讀 fd 會把較晚的資料（例如第二行的 Enter）接到第一行後面，第二行因此
/// 卡在 pending、之後與下一行黏在一起。pending 未取完前不續讀，逐行依序處理。
pub fn may_drain_stdin(is_interactive: bool, stdin_pre_typed: bool) -> bool {
    is_interactive && !stdin_pre_typed && !oh_my_moda_ui::stdin_gate::has_pending()
}

fn decode_line(buf: Vec<u8>) -> RawLine {
    match String::from_utf8(buf) {
        Ok(text) => RawLine::Text(text),
        Err(e) => RawLine::InvalidUtf8(String::from_utf8_lossy(e.as_bytes()).into_owned()),
    }
}

/// What the interactive loop does with the next stdin line.
#[derive(Debug, PartialEq, Eq)]
pub enum NextLine {
    /// Stdin reached EOF: leave the loop.
    Eof,
    /// A line to process.
    Line(String),
    /// The line was discarded (invalid UTF-8 on a TTY): prompt again.
    Skip,
}

/// Warning shown when a TTY line is discarded for invalid UTF-8.
pub fn invalid_utf8_warning(lossy: &str) -> String {
    format!(
        "ommd: input discarded: line is not valid UTF-8 ({}). \
         Enable UTF-8 line editing with `stty iutf8`.",
        lossy.trim_end()
    )
}

/// Decide the outcome of one read. `tty` selects the invalid-UTF-8 policy:
/// TTY → warn and skip; non-TTY → explicit error (`Err`, caller exits 1).
pub fn classify<W: Write>(raw: io::Result<RawLine>, tty: bool, warn: &mut W) -> io::Result<NextLine> {
    match raw? {
        RawLine::Eof => Ok(NextLine::Eof),
        RawLine::Text(text) => Ok(NextLine::Line(text)),
        RawLine::InvalidUtf8(lossy) if tty => {
            let _ = writeln!(warn, "{}", invalid_utf8_warning(&lossy));
            Ok(NextLine::Skip)
        }
        RawLine::InvalidUtf8(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )),
    }
}

/// Read the next interactive line from stdin. Read errors (and invalid UTF-8
/// on a non-TTY stdin) print "Error reading input" and exit 1, as before.
pub fn next_stdin_line(tty: bool) -> NextLine {
    let raw = read_raw_line_with_pending(&mut io::stdin().lock());
    match classify(raw, tty, &mut io::stderr()) {
        Ok(next) => next,
        Err(e) => {
            eprintln!("Error reading input: {}", e);
            std::process::exit(1);
        }
    }
}

/// Best-effort: set IUTF8 on a stdin TTY so backspace erases a whole UTF-8
/// character. Any failure is ignored. Returns true when the flag is set.
pub fn enable_iutf8() -> bool {
    use std::io::IsTerminal;
    if !io::stdin().is_terminal() {
        return false;
    }
    set_iutf8()
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn set_iutf8() -> bool {
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut t) } != 0 {
        return false;
    }
    if t.c_iflag & libc::IUTF8 != 0 {
        return true;
    }
    t.c_iflag |= libc::IUTF8;
    unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &t) == 0 }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn set_iutf8() -> bool {
    false
}

/// stdin 緩衝區是否已有可讀資料（不阻塞）。
/// 用於區分「預先輸入的多行指令」（啟動前已在緩衝區，各行各自提交）與
/// 「read_line 阻塞後才到的貼上爆發」（續讀併為單一單元）（D-018，FR-201-02，AC-201-01/05）。
#[cfg(unix)]
pub fn stdin_has_buffered_data() -> bool {
    use std::os::fd::AsRawFd;
    let fd = std::io::stdin().as_raw_fd();
    let mut pfd: libc::pollfd = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    unsafe { libc::poll(&mut pfd, 1, 0) > 0 && pfd.revents & libc::POLLIN != 0 }
}

#[cfg(not(unix))]
pub fn stdin_has_buffered_data() -> bool {
    false
}

/// REQ-201：首個 prompt 印出前探 stdin。互動 TTY 下等待最多 100 ms；stdin 已有資料
/// 則視為預先輸入的多行指令（各行各自提交），否則阻塞後到的資料視為貼上爆發，
/// 續讀併為單一輸入單元（D-018 / AC-201-05）。
pub fn stdin_pre_typed() -> bool {
    if !crate::render::interactive() {
        return false;
    }
    // D-149：啟動時的詢問已把先輸入的內容移到保留區。
    if oh_my_moda_ui::stdin_gate::has_pending() {
        return true;
    }
    let mut waited = 0;
    while waited < 20 && !stdin_has_buffered_data() {
        std::thread::sleep(std::time::Duration::from_millis(5));
        waited += 5;
    }
    stdin_has_buffered_data()
}

#[cfg(test)]
mod tests;
