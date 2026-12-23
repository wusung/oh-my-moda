//! 有時限地執行子行程；逾時或 panic 時一律結束並回收。

use super::Run;
use std::fs::File;
use std::io::{Read, Seek};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);

/// 離開作用域時結束並回收子行程。
struct Guard(Child);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// 沒有終端機（stdin 為 /dev/null）地執行到結束。
/// 輸出寫入暫存檔而非管線：背景行程會繼承 stdout，用管線會等不到結尾。
#[track_caller]
pub fn run(mut cmd: Command) -> Run {
    let (mut out, mut err) = (tempfile::tempfile().unwrap(), tempfile::tempfile().unwrap());
    cmd.stdin(Stdio::null()).stdout(out.try_clone().unwrap()).stderr(err.try_clone().unwrap());
    let mut child = Guard(cmd.spawn().expect("spawn ommd"));
    let deadline = Instant::now() + LIMIT;
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            return Run { code: status.code(), stdout: read(&mut out), stderr: read(&mut err) };
        }
        if Instant::now() >= deadline {
            drop(child);
            panic!("逾時：{cmd:?} 未結束\nstdout：{}\nstderr：{}", read(&mut out), read(&mut err));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn read(file: &mut File) -> String {
    let mut bytes = Vec::new();
    file.rewind().unwrap();
    file.read_to_end(&mut bytes).unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}
