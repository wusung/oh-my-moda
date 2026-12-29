//! 代理目錄的走訪與檔案讀取（REQ-332 FR-332-01、NFR-332-02）。
//!
//! - 只收一般檔案（符號連結解析後仍須是一般檔案）；FIFO、裝置、socket 一律略過，避免卡住。
//! - 副檔名區分大小寫，只收 `.md`（A7：`.MD`、`.txt` 略過）。
//! - 目錄以真實路徑記錄，已走訪者不再進入，避免符號連結迴圈（NFR-332-02）。
//! - 深度上限 [`MAX_DEPTH`]，超過的子目錄不進入。
//! - 讀取前先看大小，讀取時也以 [`MAX_FILE_BYTES`] 截斷（NFR-332-01：單檔上限 1 MB）。

use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

/// 子目錄最大深度（根為 0）。
const MAX_DEPTH: usize = 8;

/// 單一檔案上限（位元組）。
pub(super) const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// 走訪 `root` 收集所有 `.md` 檔，依路徑排序。`root` 不存在時為空。
pub(super) fn collect(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut visited = HashSet::new();
    walk(root, 0, &mut visited, &mut out);
    out.sort();
    out
}

fn walk(dir: &Path, depth: usize, visited: &mut HashSet<PathBuf>, out: &mut Vec<PathBuf>) {
    let Ok(real) = dir.canonicalize() else { return };
    if !visited.insert(real) {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    children.sort();
    for child in children {
        // metadata 會跟隨符號連結；斷掉的連結回 Err，略過。
        let Ok(meta) = std::fs::metadata(&child) else { continue };
        if meta.is_dir() {
            if depth < MAX_DEPTH {
                walk(&child, depth + 1, visited, out);
            }
        } else if meta.is_file() && child.extension().is_some_and(|e| e == "md") {
            out.push(child);
        }
    }
}

/// 讀取一般檔案的文字內容。超過上限、非一般檔、非 UTF-8 都回傳原因字串。
pub(super) fn read_capped(path: &Path) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("無法讀取：{e}"))?;
    if !meta.is_file() {
        return Err("不是一般檔案，略過".to_string());
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!("檔案超過 {MAX_FILE_BYTES} 位元組上限，略過"));
    }
    let file = std::fs::File::open(path).map_err(|e| format!("無法讀取：{e}"))?;
    let mut buf = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("無法讀取：{e}"))?;
    if buf.len() as u64 > MAX_FILE_BYTES {
        return Err(format!("檔案超過 {MAX_FILE_BYTES} 位元組上限，略過"));
    }
    String::from_utf8(buf).map_err(|_| "不是 UTF-8 文字，略過".to_string())
}
