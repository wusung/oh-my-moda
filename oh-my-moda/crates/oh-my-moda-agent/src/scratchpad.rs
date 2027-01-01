//! REQ-197: Session scratchpad directory.
//!
//! ommd 為每個 session 建立一個專屬暫存目錄，供模型放置中間產物
//! （中間結果、輔助腳本、草稿），讀寫不需權限提示。路徑規則對照
//! Claude Code 的 Session scratchpad directory，採用 ommd 自有 `OMMD_*`
//! 命名（REQ-184）。
//!
//! Linux 路徑：`<root>/ommd-<uid>/<slug>/<session-id>/scratchpad/`
//!   - `<root>` = `OMMD_TMPDIR`（若設且非空）＞ `${TMPDIR:-/tmp}`
//!   - `<uid>` = 當前使用者 uid（Windows 不依賴 uid，固定 "0"）
//!   - `<slug>` = cwd 中所有非 `[A-Za-z0-9]` 字元替換為 `-`
//!   - `<session-id>` = ommd session UUID（與 `~/.moda/sessions/<id>.messages.jsonl` 同名）
//! Windows 路徑：`<root>\ommd\<hash16>\<session-id>\scratchpad\`（hash16 = slug SHA-256 前 16 hex）

use std::path::{Path, PathBuf};
use std::env;
use std::sync::atomic::{AtomicBool, Ordering};

use oh_my_moda_config::env::ensure_dir_700;
use oh_my_moda_config::tool_names::path_key;

/// REQ-197-05：解析 scratchpad 根目錄。
/// `OMMD_TMPDIR` 非空時作為根；否則 Unix 用 `${TMPDIR:-/tmp}`，Windows 用 `%TEMP%`。
fn scratchpad_root() -> PathBuf {
    if let Ok(v) = env::var("OMMD_TMPDIR") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    #[cfg(unix)]
    {
        return env::var("TMPDIR")
            .ok()
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp"));
    }
    #[cfg(not(unix))]
    {
        return env::var("TEMP")
            .ok()
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows\Temp"));
    }
}

/// REQ-197 對應設計：取得當前使用者 uid。Unix 用 `libc::getuid()`；
/// Windows 不依賴 uid，回傳固定字串 "0"（OQ-4 已裁決）。
fn current_uid() -> String {
    #[cfg(unix)]
    {
        unsafe { libc::getuid().to_string() }
    }
    #[cfg(not(unix))]
    {
        "0".to_string()
    }
}

/// REQ-197 對應設計：slug ＝ cwd 中所有非 `[A-Za-z0-9]` 字元替換為 `-`。
fn slugify(cwd: &Path) -> String {
    cwd.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
}

/// REQ-197-10（Windows，AC-197-10）：Windows 路徑用 `<root>\ommd\<hash16>\<session-id>\scratchpad\`，
/// hash16 ＝ SHA-256(slug) 的小寫 hex 前 16 個字元。此函式僅在 Windows 編譯；
/// 實作說明見 oh-my-moda/docs/qa/SA-214-windows-scratchpad.md。
fn sha256_hex16(data: &[u8]) -> String {
    // FIPS 180-4 SHA-256（純 Rust，避免新增 crypto crate 相依）。
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter()
        .flat_map(|v| v.to_be_bytes())
        .map(|b| format!("{:02x}", b))
        .collect::<String>()
        .chars()
        .take(16)
        .collect()
}

/// 所有 session 的 scratchpad 所在的樹：Unix `<root>/ommd-<uid>`、Windows `<root>\ommd`。
/// 底下的結構為 `<專案>/<session-id>/scratchpad`；保留期清理（REQ-176）也由此找目錄。
pub fn tree_root() -> PathBuf {
    let name = if cfg!(windows) { "ommd".to_string() } else { format!("ommd-{}", current_uid()) };
    scratchpad_root().join(name)
}

/// 沙箱內可寫的每使用者暫存目錄（REQ-073）：（整棵樹, 其中給 `TMPDIR` 用的 `tmp`）。
/// 專案層的名稱由絕對路徑轉成，必以 `-` 開頭，不會與 `tmp` 相同。無法使用時回 `None`。
pub fn user_tmp() -> Option<(PathBuf, PathBuf)> {
    let tree = tree_root();
    let tmp = tree.join("tmp");
    for dir in [&tree, &tmp] {
        if !dir.exists() {
            ensure_dir_700(dir).ok()?;
        }
        if !is_own_dir(dir) {
            return None;
        }
    }
    Some((tree.canonicalize().ok()?, tmp.canonicalize().ok()?))
}

/// REQ-197-09：`path` 本身是目錄（不是符號連結）且屬於目前使用者。
pub fn is_own_dir(path: &Path) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.uid() != unsafe { libc::getuid() } {
            return false;
        }
    }
    meta.is_dir()
}

/// REQ-197-09：由 `tree` 起逐層建立到 `<專案>/<session-id>/scratchpad`，每層 0700。
/// 任何一層是符號連結、不是目錄或屬於他人 → `Err`（說明文字），不跟隨也不在其中建立東西。
fn create_tree(tree: &Path, project: &str, session_id: &str) -> Result<PathBuf, String> {
    let mut dir = tree.to_path_buf();
    for next in [Some(project), Some(session_id), Some("scratchpad"), None] {
        let absent = matches!(std::fs::symlink_metadata(&dir), Err(e) if e.kind() == std::io::ErrorKind::NotFound);
        if absent {
            std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create {dir:?}: {e}"))?;
        }
        if !is_own_dir(&dir) {
            return Err(format!("refusing to use {dir:?} (a symlink, not a directory, or owned by another user)"));
        }
        ensure_dir_700(&dir).map_err(|e| format!("cannot create {dir:?}: {e}"))?;
        if let Some(name) = next {
            dir.push(name);
        }
    }
    Ok(dir)
}

/// REQ-197-01：session scratchpad 目錄。
///
/// session 啟動時立即建立 `<root>/ommd-<uid>/<slug>/<session-id>/scratchpad/`；
/// `ommd-<uid>` 層以 0700 建立；已存在則沿用；建立失敗走降級，
/// 不 panic、不中斷 session（FR-197-08）。
pub struct Scratchpad {
    /// Scratchpad 絕對路徑（啟用時）。
    pub dir: PathBuf,
    /// 是否成功啟用；失敗時為 false，session 照常運行（FR-197-08 降級）。
    pub enabled: bool,
    /// Session id（與目錄同名）。
    pub session_id: String,
}

/// REQ-197-02：scratchpad 內的檔案讀寫不觸發權限提示；deny 規則仍優先。
///
/// D-164：只豁免以 `path` 指定單一檔案的工具，並以解析連結與 `..` 後的實際路徑比對；
/// 其他工具（含 `bash`）與無法確定實際路徑的情況一律不豁免。
pub fn exempts_permission(
    scratchpad_dir: Option<&Path>,
    rule: &oh_my_moda_config::permission_rules::RuleDecision,
    tool_name: &str,
    tool_args: &serde_json::Value,
    cwd: &Path,
) -> bool {
    use oh_my_moda_config::permission_rules::RuleDecision;
    if !matches!(rule, RuleDecision::Deny(_)) && matches!(tool_name, "glob" | "grep") {
        return scratchpad_dir.is_some_and(|dir| exempts_search(dir, tool_name, tool_args, cwd));
    }
    if matches!(rule, RuleDecision::Deny(_)) || !matches!(tool_name, "read" | "write" | "edit" | "NotebookEdit") {
        return false;
    }
    let path_key = path_key(tool_name);
    let path = tool_args.get(path_key).and_then(serde_json::Value::as_str).filter(|p| !p.is_empty());
    let (Some(dir), Some(path)) = (scratchpad_dir, path) else {
        return false;
    };
    match (dir.canonicalize(), resolve_real_path(&cwd.join(path))) {
        (Ok(root), Some(target)) => target.starts_with(root),
        _ => false,
    }
}

/// AC-172-19：blockReads 生效時，glob／grep 搜尋 scratchpad 也免詢問。只在此時豁免，因為
/// 結果由 `read_fence` 過濾；未設鍵時 grep 會讀取 scratchpad 內指向外部的檔案連結。
fn exempts_search(dir: &Path, tool_name: &str, args: &serde_json::Value, cwd: &Path) -> bool {
    use oh_my_moda_config::{block, permission::resolve::resolve_path};
    let key = if tool_name == "glob" {
        // D-392：glob 以 `path` 參數存在時，以它為搜尋根目錄與圍檢關鍵字。
        if args.get("path").and_then(serde_json::Value::as_str).is_some_and(|p| !p.is_empty()) {
            "path"
        } else {
            "pattern"
        }
    } else {
        "path"
    };
    let Some(raw) = args.get(key).and_then(serde_json::Value::as_str).filter(|_| block::reads_blocked()) else {
        return false;
    };
    let root = if tool_name == "glob" { block::glob_root(raw) } else { PathBuf::from(raw) };
    match (dir.canonicalize(), resolve_path(&root, cwd)) {
        (Ok(pad), Some(target)) => target.starts_with(pad),
        _ => false,
    }
}

/// 解析 `path` 實際指向的位置；尚不存在的部分接在最近的既有祖先之後。
/// 遇到懸空連結、不存在的部分含 `..`，或任何無法解析的情況 → None。
fn resolve_real_path(path: &Path) -> Option<PathBuf> {
    // 重組以去掉結尾的 `/`，否則 `symlink_metadata` 會跟隨連結而看不出懸空。
    let mut ancestor: PathBuf = path.components().collect();
    let mut missing = Vec::new();
    loop {
        if let Ok(real) = ancestor.canonicalize() {
            return Some(missing.iter().rev().fold(real, |p, name| p.join(name)));
        }
        match std::fs::symlink_metadata(&ancestor) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => return None,
        }
        missing.push(ancestor.file_name()?.to_os_string()); // `..` 沒有 file_name
        if !ancestor.pop() {
            return None;
        }
    }
}

impl Scratchpad {
    /// REQ-197-08 降級：回傳 `enabled: false` 的實例；警告每個行程只印一次
    /// （子代理等之後的嘗試多半因同一原因失敗，不重複警告）。
    fn disabled(session_id: String, reason: &str) -> Self {
        static WARNED: AtomicBool = AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::SeqCst) {
            eprintln!("warning: scratchpad: {reason}; scratchpad disabled for this session");
        }
        Self { dir: PathBuf::new(), enabled: false, session_id }
    }

    /// REQ-197-01：建立 session scratchpad 目錄。建立失敗時回傳
    /// `enabled: false` 的實例，呼叫方據此決定是否注入 system prompt、
    /// hooks 欄位與子程序 env。
    pub fn new(session_id: &str) -> Self {
        let session_id = session_id.to_string();
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let slug = slugify(&cwd);
        // AC-197-10：Windows 的專案層用 hash16，避免路徑過長。
        let project = if cfg!(windows) { sha256_hex16(slug.as_bytes()) } else { slug };
        match create_tree(&tree_root(), &project, &session_id) {
            Ok(dir) => Self { dir, enabled: true, session_id },
            Err(reason) => Self::disabled(session_id, &reason),
        }
    }

    /// REQ-197-03：非 bare 模式的 system prompt 說明段。bare 模式由呼叫者
    /// 回傳 None（不注入說明段，但機制照常生效）。
    pub fn prompt_section(&self) -> Option<String> {
        if !self.enabled {
            return None;
        }
        Some(format!(
            "Scratchpad: {}\n\
             Use this directory for intermediate products (drafts, scratch scripts, temporary output).\n\
             Files here are session-scoped and will be cleared together with session data;\n\
             do not place deliverables here—write deliverables back to the project.",
            self.dir.display()
        ))
    }

    /// REQ-197-02：檢查給定路徑是否位於 scratchpad 樹內，用於權限豁免判斷。
    pub fn is_within(&self, path: &Path) -> bool {
        if !self.enabled {
            return false;
        }
        path.starts_with(&self.dir)
    }
}

impl Default for Scratchpad {
    fn default() -> Self {
        Self {
            dir: PathBuf::new(),
            enabled: false,
            session_id: String::new(),
        }
    }
}

#[cfg(test)]
mod tests;
