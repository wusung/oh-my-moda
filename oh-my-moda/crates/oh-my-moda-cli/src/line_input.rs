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
    match String::from_utf8(buf) {
        Ok(text) => Ok(RawLine::Text(text)),
        Err(e) => Ok(RawLine::InvalidUtf8(
            String::from_utf8_lossy(e.as_bytes()).into_owned(),
        )),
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
    let raw = read_raw_line(&mut io::stdin().lock());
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

#[cfg(test)]
mod tests;
