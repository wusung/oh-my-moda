//! 代理目錄的走訪與檔案讀取（REQ-332 FR-332-01、NFR-332-01、02）。
//!
//! - 只收一般檔案（符號連結解析後仍須是一般檔案）；FIFO、裝置、socket 一律略過。
//! - 副檔名區分大小寫，只收 `.md`（A7：`.MD`、`.txt` 略過）。
//! - 目錄以真實路徑記錄，已走訪者不再進入，避免符號連結迴圈（NFR-332-02）。
//! - 連結目標是掃描根目錄的上層（含 `/`、repo 根）時不進入，避免陌生 repo 的連結掃到整顆磁碟。
//! - 深度上限 [`MAX_DEPTH`]；每個掃描根最多處理 [`MAX_ENTRIES`] 個目錄項目，超過即停止並回報。
//! - 讀取以 `O_NONBLOCK` 開啟，再以已開啟檔案的 metadata 判斷，避免 FIFO 卡住。

use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

/// 子目錄最大深度（根為 0）。
const MAX_DEPTH: usize = 8;

/// 每個掃描根最多處理的目錄項目數（NFR-332-01）。
pub(super) const MAX_ENTRIES: usize = 10_000;

/// 單一檔案上限（位元組）。
pub(super) const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// 一次走訪的結果。`truncated` 為 true 表示超過項目上限而停止，呼叫方須警告一次。
#[derive(Debug, Default)]
pub(super) struct Scan {
    pub(super) files: Vec<PathBuf>,
    pub(super) truncated: bool,
}

/// 走訪 `root` 收集所有 `.md` 檔，依路徑排序。`root` 不存在時為空。
pub(super) fn collect(root: &Path) -> Scan {
    collect_limited(root, MAX_ENTRIES)
}

/// 同 [`collect`]，但項目上限由參數傳入（測試用小值驗證截斷）。
pub(super) fn collect_limited(root: &Path, max_entries: usize) -> Scan {
    let mut scan = Scan::default();
    let Ok(root_real) = root.canonicalize() else { return scan };
    let mut walker = Walker {
        root_real,
        visited: HashSet::new(),
        budget: max_entries,
        scan: &mut scan,
    };
    walker.walk(root, 0);
    scan.files.sort();
    scan
}

struct Walker<'a> {
    /// 掃描根的真實路徑；其所有上層目錄不可被連結進入。
    root_real: PathBuf,
    visited: HashSet<PathBuf>,
    /// 剩餘可處理的目錄項目數。
    budget: usize,
    scan: &'a mut Scan,
}

impl Walker<'_> {
    fn walk(&mut self, dir: &Path, depth: usize) {
        if self.scan.truncated {
            return;
        }
        let Ok(real) = dir.canonicalize() else { return };
        if !self.visited.insert(real) {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        // 列舉時最多收 budget+1 筆；超過即截斷，不把超大目錄整個讀入記憶體。
        let cap = self.budget.saturating_add(1);
        let mut children: Vec<PathBuf> = Vec::new();
        for entry in entries.flatten() {
            if children.len() >= cap {
                self.scan.truncated = true;
                break;
            }
            children.push(entry.path());
        }
        children.sort();
        for child in children {
            if self.budget == 0 {
                self.scan.truncated = true;
                return;
            }
            self.budget -= 1;
            // metadata 會跟隨符號連結；斷掉的連結回 Err，略過。
            let Ok(meta) = std::fs::metadata(&child) else { continue };
            if meta.is_dir() {
                if depth < MAX_DEPTH && !self.is_ancestor_of_root(&child) {
                    self.walk(&child, depth + 1);
                }
                if self.scan.truncated {
                    return;
                }
            } else if meta.is_file() && child.extension().is_some_and(|e| e == "md") {
                self.scan.files.push(child);
            }
        }
    }

    /// `child` 的真實路徑是否為掃描根的上層（或根本身）。上層包含 repo 根與 `/`。
    fn is_ancestor_of_root(&self, child: &Path) -> bool {
        let Ok(real) = child.canonicalize() else { return true };
        self.root_real.starts_with(&real)
    }
}

/// 讀取一般檔案的文字內容。以 `O_NONBLOCK` 開啟，再用已開啟檔案判斷類型與大小；
/// 超過上限、非一般檔、非 UTF-8 都回傳原因字串。
pub(super) fn read_capped(path: &Path) -> Result<String, String> {
    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // FIFO 在沒有寫端時 open 會卡住；非阻塞開啟後由 metadata 判斷，不會進入讀取。
        opts.custom_flags(libc::O_NONBLOCK);
    }
    let file = opts.open(path).map_err(|e| format!("無法讀取：{e}"))?;
    let meta = file.metadata().map_err(|e| format!("無法讀取：{e}"))?;
    if !meta.is_file() {
        return Err("不是一般檔案，略過".to_string());
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!("檔案超過 {MAX_FILE_BYTES} 位元組上限，略過"));
    }
    let mut buf = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("無法讀取：{e}"))?;
    if buf.len() as u64 > MAX_FILE_BYTES {
        return Err(format!("檔案超過 {MAX_FILE_BYTES} 位元組上限，略過"));
    }
    String::from_utf8(buf).map_err(|_| "不是 UTF-8 文字，略過".to_string())
}
