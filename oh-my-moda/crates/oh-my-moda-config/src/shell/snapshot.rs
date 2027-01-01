//! FR-320-11：`~/.bashrc` 快照（別名、函式、shell 選項）。
//!
//! 第一次 Bash 工具執行前，載入一次 `~/.bashrc`，存下別名、函式與 shell 選項，
//! 供之後的命令使用。不保存環境變數與 `PATH`。載入時的環境依 FR-320-04。
//! 上限 10 秒與 1 MB。失敗時不使用快照並寫入 debug log，不改用 login shell。
//! 快照檔權限 0600，內容不寫入 log。

use super::Shell;
use crate::debug;
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const LOAD_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_OUTPUT: usize = 1_048_576; // 1 MB

/// `~/.bashrc` 載入結果：別名與供後續命令 `source` 的快照檔。
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Snapshot {
    /// 別名：(名稱，展開後的命令文字)。
    pub aliases: Vec<(String, String)>,
    /// 存有 alias/function/shopt 設定的快照檔（0600）。
    pub path: Option<std::path::PathBuf>,
}

static SNAPSHOT: OnceLock<Option<Snapshot>> = OnceLock::new();

/// 載入 `~/.bashrc` 快照（整個行程最多一次）。`shell` 必須是 bash。
pub fn bashrc_snapshot(shell: &Shell) -> Option<Snapshot> {
    match SNAPSHOT.get_or_init(|| load_once(shell)) {
        Some(s) => Some(s.clone()),
        None => None,
    }
}

fn load_once(shell: &Shell) -> Option<Snapshot> {
    if shell.kind() != crate::bash_script::ShellKind::Bash {
        return None;
    }
    let Ok(home) = std::env::var("HOME") else { return None };
    let bashrc = Path::new(&home).join(".bashrc");
    if !bashrc.is_file() {
        return None;
    }
    // source ~/.bashrc（--noprofile --norc 不妨礙手動 source），然後輸出 alias、函式與全部 shopt 選項。
    // 載入環境由 `Shell::command` 處理：移除金鑰與 FR-320-04 的六個變數，設 SHELL，保留匯出函式。
    // alias 與 shopt 都寫入快照檔，讓後續 `source` 能重現別名與選項（globstar 等）。
    let script = format!("source '{}' 2>/dev/null; alias; declare -f; shopt -p", bashrc.display());
    let mut cmd = shell.command(&script);
    cmd.stdout(Stdio::piped()).stdin(Stdio::null()).stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let (send, receive) = mpsc::channel();
    let _reader = std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = std::io::Read::read_to_end(&mut stdout, &mut text);
        let _ = send.send(text);
    });
    let start = Instant::now();
    let timed_out = loop {
        match child.try_wait().ok()? {
            Some(_) => break false,
            None if start.elapsed() < LOAD_TIMEOUT => std::thread::sleep(Duration::from_millis(5)),
            None => break true,
        }
    };
    if timed_out {
        let _ = child.kill();
        let _ = child.wait();
        debug::log("shell", "~/.bashrc snapshot load timed out");
        return None;
    }
    let output_bytes = receive.recv_timeout(Duration::from_secs(5)).ok().unwrap_or_default();
    if output_bytes.len() > MAX_OUTPUT {
        debug::log("shell", "~/.bashrc snapshot output too large");
        return None;
    }
    let text = String::from_utf8_lossy(&output_bytes);
    let mut aliases = Vec::new();
    let mut body = String::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("alias ") {
            if let Some((name, value)) = parse_alias(rest) {
                aliases.push((name, value));
            }
            // 別名也要寫入快照檔，讓後續 `source` 重現別名（FR-320-11）。
            body.push_str(line);
            body.push('\n');
            continue;
        }
        body.push_str(line);
        body.push('\n');
    }
    let path = write_snapshot(&body)?;
    Some(Snapshot { aliases, path: Some(path) })
}

/// 解析 `alias` 輸出的一行：`name='value'` 或 `name=value`。
fn parse_alias(rest: &str) -> Option<(String, String)> {
    let (name, value) = rest.split_once('=')?;
    let name = name.trim();
    if name.is_empty() || name.contains([' ', '\t']) {
        return None;
    }
    let mut value = value.trim();
    if let Some(v) = value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')) {
        value = v;
    } else if let Some(v) = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        value = v;
    }
    Some((name.to_string(), value.to_string()))
}

/// 寫入 0600 的快照檔。
fn write_snapshot(body: &str) -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir();
    let path = dir.join(format!(".ommd-bashrc-snapshot-{}", std::process::id()));
    let mut file = std::fs::File::create(&path).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600)).ok()?;
    }
    std::fs::write(&path, body).ok()?;
    Some(path)
}
