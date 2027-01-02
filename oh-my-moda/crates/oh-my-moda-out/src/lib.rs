//! D-350：讀端提早關閉（`ommd -p … | head`）時不可 panic。
//!
//! 同名覆蓋 `println!`、`print!`、`eprintln!`、`eprint!`：只忽略 `BrokenPipe`，其他寫入錯誤
//! 與標準版本一樣 panic。使用的 crate 在根寫 `#[cfg(not(test))] #[macro_use] extern crate`，
//! 測試建置保留標準版本（輸出擷取才有效）。

use std::fmt::Arguments;
use std::io::{self, ErrorKind, Write};

/// `BrokenPipe` 視為成功：讀端已不需要更多輸出。其他錯誤原樣回傳。
pub fn ignore_broken_pipe(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}

/// 沒有終點的輸出（跟隨背景工作、遠端控制對話）用：讀端關閉就以結束碼 0 結束行程。
/// 其他錯誤原樣回傳。
pub fn exit_on_broken_pipe(result: io::Result<()>) -> io::Result<()> {
    if result.as_ref().is_err_and(|e| e.kind() == ErrorKind::BrokenPipe) {
        std::process::exit(0);
    }
    result
}

#[doc(hidden)]
pub fn stdout(args: Arguments<'_>) {
    if let Err(e) = ignore_broken_pipe(io::stdout().write_fmt(args)) {
        panic!("failed printing to stdout: {e}");
    }
}

#[doc(hidden)]
pub fn stderr(args: Arguments<'_>) {
    if let Err(e) = ignore_broken_pipe(io::stderr().write_fmt(args)) {
        panic!("failed printing to stderr: {e}");
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::stdout(::core::format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::stdout(::core::format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::stdout(::core::format_args!("{}\n", ::core::format_args!($($arg)*)))
    };
}

#[macro_export]
macro_rules! eprint {
    ($($arg:tt)*) => {
        $crate::stderr(::core::format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! eprintln {
    () => {
        $crate::stderr(::core::format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::stderr(::core::format_args!("{}\n", ::core::format_args!($($arg)*)))
    };
}

#[cfg(test)]
mod tests {
    use super::ignore_broken_pipe;
    use std::io::{Error, ErrorKind};

    #[test]
    fn d350_only_broken_pipe_is_ignored() {
        assert!(ignore_broken_pipe(Err(Error::from(ErrorKind::BrokenPipe))).is_ok());
        assert!(ignore_broken_pipe(Err(Error::from(ErrorKind::PermissionDenied))).is_err());
    }
}
