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

use oh_my_moda_config::env::ensure_dir_700;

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
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp"));
    }
    #[cfg(not(unix))]
    {
        return env::var("TEMP")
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
        libc::getuid().to_string()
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

/// REQ-197-09 安全：檢查 `ommd-<uid>` 目錄。若已存在且屬主非本人或
/// 非目錄 → 拒用該樹（FR-197-08 降級）。
fn check_uid_root(root_dir: &Path, uid: &str) -> bool {
    if !root_dir.exists() {
        return true; // 尚未建立，可建立
    }
    let metadata = match std::fs::metadata(root_dir) {
        Ok(m) => m,
        Err(_) => return false,
    };
    if !metadata.is_dir() {
        return false; // 不是目錄，拒用
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let Ok(uid_num) = uid.parse::<u32>() else {
            return false;
        };
        if metadata.uid() != uid_num {
            return false; // 屬主非本人
        }
    }
    true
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

impl Scratchpad {
    /// REQ-197-01：建立 session scratchpad 目錄。建立失敗時回傳
    /// `enabled: false` 的實例，呼叫方據此決定是否注入 system prompt、
    /// hooks 欄位與子程序 env。
    pub fn new(session_id: &str) -> Self {
        let session_id = session_id.to_string();
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let root = scratchpad_root();
        let uid = current_uid();
        let slug = slugify(&cwd);

        let uid_root = root.join(format!("ommd-{}", uid));

        // REQ-197-09：若 omod-<uid> 已存在且屬主非本人或非目錄 → 拒用。
        if !check_uid_root(&uid_root, &uid) {
            eprintln!(
                "warning: scratchpad: refusing to use {uid_root:?} (owned by another user or not a directory); scratchpad disabled for this session"
            );
            return Self {
                dir: PathBuf::new(),
                enabled: false,
                session_id,
            };
        }

        // 建立 omod-<uid>（0700，REQ-197-01）。
        if let Err(e) = ensure_dir_700(&uid_root) {
            eprintln!(
                "warning: scratchpad: cannot create {uid_root:?}: {e}; scratchpad disabled for this session"
            );
            return Self {
                dir: PathBuf::new(),
                enabled: false,
                session_id,
            };
        }

        let dir = uid_root.join(&slug).join(&session_id).join("scratchpad");

        // REQ-197-09：不跟隨 symlink。若最終路徑已存在且為 symlink → 拒用。
        if dir.exists() {
            if let Ok(m) = std::fs::symlink_metadata(&dir) {
                if m.file_type().is_symlink() {
                    eprintln!(
                        "warning: scratchpad: {dir:?} is a symlink; refusing to follow, scratchpad disabled for this session"
                    );
                    return Self {
                        dir: PathBuf::new(),
                        enabled: false,
                        session_id,
                    };
                }
            }
        }

        // 建立 scratchpad 目錄（含中間層）。
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!(
                "warning: scratchpad: cannot create {dir:?}: {e}; scratchpad disabled for this session"
            );
            return Self {
                dir: PathBuf::new(),
                enabled: false,
                session_id,
            };
        }

        // 建立後驗證型別（非 symlink，FR-197-09）。
        match std::fs::symlink_metadata(&dir) {
            Ok(m) if m.file_type().is_symlink() => {
                eprintln!(
                    "warning: scratchpad: {dir:?} is a symlink after creation; refusing, scratchpad disabled for this session"
                );
                let _ = std::fs::remove_dir_all(&dir);
                return Self {
                    dir: PathBuf::new(),
                    enabled: false,
                    session_id,
                };
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!(
                    "warning: scratchpad: cannot stat {dir:?}: {e}; scratchpad disabled for this session"
                );
                return Self {
                    dir: PathBuf::new(),
                    enabled: false,
                    session_id,
                };
            }
        }

        Self {
            dir,
            enabled: true,
            session_id,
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
