//! FR-320-11：`~/.bashrc` 快照（別名、函式、shell 選項）。
//!
//! 第一次 Bash 工具執行前，載入一次 `~/.bashrc`，存下別名、函式與 shell 選項，
//! 供之後的命令使用。不保存環境變數與 `PATH`。載入時的環境依 FR-320-04。
//! 上限 10 秒與 1 MB。失敗時不使用快照並寫入 debug log，不改用 login shell。
//! 快照檔權限 0600，內容不寫入 log。

use super::Shell;
use crate::debug;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const LOAD_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_OUTPUT: usize = 1_048_576; // 1 MB

/// 快照實體；由 `Snapshot` 以 `Arc` 共享，只有最後一個擁有者（行程結束時的
/// `SNAPSHOT`）會負責刪除快照檔，避免 `bashrc_snapshot()` 傳出的 clone 副本提前
/// 清除檔案。
#[derive(Debug)]
struct SnapshotInner {
    /// 別名：(名稱，展開後的命令文字)。
    aliases: Vec<(String, String)>,
    /// `.bashrc` 定義的函式名稱（用於權限判定：函式名稱不得被當成唯讀命令）。
    functions: Vec<String>,
    /// 存有 alias/function/shopt 設定的快照檔（0600，私有目錄，建立時即設權限）。
    path: Option<std::path::PathBuf>,
}

/// `~/.bashrc` 載入結果：別名、函式名稱，以及供後續命令 `source` 的快照檔。
#[derive(Debug)]
pub struct Snapshot {
    inner: Arc<SnapshotInner>,
}

impl Snapshot {
    pub fn aliases(&self) -> &[(String, String)] { &self.inner.aliases }
    pub fn functions(&self) -> &[String] { &self.inner.functions }
    pub fn path(&self) -> Option<&std::path::Path> { self.inner.path.as_deref() }
}

impl Clone for Snapshot {
    fn clone(&self) -> Self {
        Self { inner: Arc::clone(&self.inner) }
    }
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
    let script = format!(
        "PS1=' ' source '{}' 2>/dev/null; shopt -u extglob failglob; alias; declare -f; shopt -p",
        bashrc.display()
    );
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
    let mut functions = Vec::new();
    let mut body = String::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(rest) = line.strip_prefix("alias ") {
            if let Some((name, value)) = parse_alias(rest) {
                aliases.push((name, value));
            }
            // 別名也要寫入快照檔，讓後續 `source` 重現別名（FR-320-11）。
            body.push_str(line);
            body.push('\n');
            continue;
        }
        if let Some(name) = function_name(line, lines.peek().copied()) {
            functions.push(name);
        }
        body.push_str(line);
        body.push('\n');
    }
    let path = write_snapshot(&body)?;
    Some(Snapshot { inner: Arc::new(SnapshotInner { aliases, functions, path: Some(path) }) })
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

/// 解析 `declare -f` 輸出的函式名稱。`declare -f` 印 `name ()` 與 `{` 可能分兩行，
/// 因此 `following` 為下一行（同一行若無 `{` 時檢查下一行是否為 `{`）。
fn function_name(line: &str, following: Option<&str>) -> Option<String> {
    let line = line.trim_end();
    let (name, rest) = line.split_once('(')?;
    let after_paren = rest.trim_start();
    if !after_paren.starts_with(')') {
        return None;
    }
    let after = after_paren[1..].trim_start();
    if !after.starts_with('{') && !following.is_some_and(|l| l.trim() == "{") {
        return None;
    }
    let name = name.trim_end();
    if name.is_empty() || name.contains([' ', '\t']) {
        return None;
    }
    let mut chars = name.chars();
    if chars.next().is_some_and(|c| c.is_ascii_digit()) {
        return None;
    }
    if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        Some(name.to_string())
    } else {
        None
    }
}

/// 寫入 0600 的快照檔：先建立本行程私有目錄（0700），再以 `create_new` 建立檔案
/// 且建立時即設 0600，避免符號連結攻擊與可預測的檔名。
fn write_snapshot(body: &str) -> Option<std::path::PathBuf> {
    let temp = std::env::temp_dir();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(std::process::id() as u128);
    let dir = temp.join(format!(".ommd-bashrc-{}-{}", std::process::id(), nonce));
    // 路徑若已是符號連結，拒絕建立，避免寫入連結目標。
    if dir.symlink_metadata().map(|m| m.file_type().is_symlink()).unwrap_or(false) {
        return None;
    }
    std::fs::create_dir(&dir).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).ok()?;
    }
    let path = dir.join("bashrc-snapshot");
    // `create_new` 確保檔案不存在（含非符號連結的既存檔案），建立時即設 0600。
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(&path).ok()?;
    file.write_all(body.as_bytes()).ok()?;
    Some(path)
}

/// 會話結束時刪除快照檔與其私有目錄，避免快照檔殘留於暫存目錄。只有最後
/// 一個 `Snapshot` 被 drop（即行程結束、SNAPSHOT 釋放）時才實際刪除。
impl Drop for Snapshot {
    fn drop(&mut self) {
        if Arc::strong_count(&self.inner) != 1 {
            return;
        }
        if let Some(path) = &self.inner.path {
            let dir = match path.parent() {
                Some(d) => d,
                None => return,
            };
            let _ = std::fs::remove_file(path);
            let _ = std::fs::remove_dir(dir);
        }
    }
}
