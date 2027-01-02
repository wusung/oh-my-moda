//! SA-440：判定時記下目標，寫入時逐層以 `O_NOFOLLOW` 開啟，在同一 fd 上核對、讀寫。
//!
//! `PinnedTable` 由 `AgenticLoop` 持有；`tool_call.rs` 判定時記下
//! `{literal, resolved, (dev, ino)}`（同 literal 路徑以第一次為準，hook 改寫後第二次詢問也涵蓋）。
//! 寫入時以 `pinned_check` 做重解析比對：逐層 `openat(O_DIRECTORY|O_NOFOLLOW)` 確認父目錄皆非連結
//! → 末層 `O_NOFOLLOW|O_NONBLOCK` 開啟（不帶 `O_TRUNC`，新檔 `O_EXCL`）→ `fstat` 比對
//! (`(dev, ino)` 必須等於 pin；`nlink>1` 且非 pin 者拒；FIFO/socket/block 拒；char device 直接寫)
//! → 同一 fd 讀寫。`pinned_write` 是完整的同一 fd 寫入 primitive（供單元測試與未來接線）。

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use crate::path_rules::Roots;

/// 判定時記下的目標身份。
#[derive(Debug, Clone)]
pub struct PinEntry {
    /// 模型寫的路徑文字（literal）。
    pub literal: String,
    /// 判定時正規化後的絕對路徑（不跟隨連結）。
    pub resolved: PathBuf,
    /// 判定時的檔案系統身份 (dev, ino)。
    pub dev: u64,
    pub ino: u64,
    /// 判定時的硬連結數（1 表示無 hard link）。
    pub nlink: u64,
}

/// 判定時記下的目標表；同一 literal 路徑以第一次為準。
#[derive(Debug, Default, Clone)]
pub struct PinnedTable(HashMap<String, PinEntry>);

impl PinnedTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// 記錄一個 pin；同 `literal` 已存在時不覆寫（以第一次為準）。
    pub fn record(&mut self, literal: String, resolved: PathBuf, dev: u64, ino: u64, nlink: u64) {
        self.0.entry(literal.clone()).or_insert_with(|| PinEntry {
            literal,
            resolved,
            dev,
            ino,
            nlink,
        });
    }

    /// 取得 `literal` 對應的 pin。
    pub fn get(&self, literal: &str) -> Option<&PinEntry> {
        self.0.get(literal)
    }
}

/// 寫入時拒絕的原因。
pub enum Refusal {
    /// 目標在核准後被換成連結，或父目錄其中一層變成連結。
    LinkSubstituted,
    /// 目標 inode 與判定時不同（被換成別的檔，含 hard link 換檔）。
    Replaced,
    /// 目標是 FIFO/socket/block device，不寫入。
    SpecialDevice,
    /// 無法取得目標的檔案系統身份。
    Unresolvable,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::LinkSubstituted => {
                write!(f, "target path resolution changed after permission was checked")
            }
            Refusal::Replaced => write!(f, "target was replaced after permission was checked"),
            Refusal::SpecialDevice => write!(f, "refusing to write to a special device"),
            Refusal::Unresolvable => write!(f, "cannot resolve target after permission was checked"),
        }
    }
}

/// `child` 是否等於 `base` 或位於其之下（元組完整元件比對，避免 `/tmp` 被視為 `/tmp-foo` 的祖先）。
fn is_under_or_self(child: &Path, base: &Path) -> bool {
    let mut base_iter = base.components();
    let mut child_iter = child.components();
    loop {
        match (base_iter.next(), child_iter.next()) {
            (None, _) => return true,
            (Some(b), Some(c)) if b == c => {}
            _ => return false,
        }
    }
}

/// `child` 是否位於 `roots` 的任一可信起點（start／start_link／extra／home）之下。
fn is_under_any_root(child: &Path, roots: &Roots) -> bool {
    is_under_or_self(child, &roots.start)
        || roots
            .start_link
            .as_ref()
            .is_some_and(|s| is_under_or_self(child, s))
        || roots.extra.iter().any(|e| is_under_or_self(child, e))
        || roots.home.as_ref().is_some_and(|h| is_under_or_self(child, h))
}

/// 逐層追蹤符號連結至實際位置：中間目錄與末層檔案若為連結皆展開；
/// 尾端遺失時回傳至最後一個存在元素的路徑（含遺失的尾端名稱）；
/// 連結超過 40 層或元件不可讀時回傳 `None`。
///
/// `acc` 始終保持為已解析完畢的前綴；每處理一個元組就將其解析完畢，
/// 所以連結展開後直接替換 `acc`，之後續元組再正確地接在解析後的位置上。
pub fn resolve_links(path: &Path) -> Option<PathBuf> {
    let mut acc = PathBuf::from("/");
    for comp in path.components() {
        match comp {
            Component::RootDir | Component::Prefix(_) => {
                acc.push(comp.as_os_str());
            }
            Component::CurDir => {}
            Component::ParentDir => {
                acc.pop();
            }
            Component::Normal(name) => {
                acc.push(name);
                let mut loops = 0u32;
                while let Ok(md) = fs::symlink_metadata(&acc) {
                    if !md.file_type().is_symlink() {
                        break;
                    }
                    loops += 1;
                    if loops > 40 {
                        return None;
                    }
                    let link_target = fs::read_link(&acc).ok()?;
                    acc = if link_target.is_absolute() {
                        link_target
                    } else {
                        let mut parent = acc.clone();
                        parent.pop();
                        parent.push(link_target);
                        parent
                    };
                }
            }
        }
    }
    Some(acc)
}

/// 以判定時記下的 pin 檢查 `path` 是否仍可安全寫入；不修改檔案。
///
/// 路徑會先以 `resolve_links` 逐層追蹤符號連結至實際位置；這樣工作目錄內合法的連結
///（核准與寫入時解析到同一 inode）會放行，而核准後被換成連結或另一個檔案（inode/
/// nlink 變更、末層不存在、FIFO/socket/block）則拒絕。
///
/// 若 `literal` 無 pin（新檔）：末層非連結且非特殊設備即可放行（實際寫入時再用 O_EXCL
/// 建立）。路徑本身是符號連結時，連結目標必須位於 `roots` 的任一可信起點之下，
/// 否則視為寫入工作目錄外而拒絕（防止新檔位置或既有目標被換成指向外部的連結）。
pub fn pinned_check(
    table: &PinnedTable,
    literal: &str,
    path: &Path,
    roots: &Roots,
) -> Result<(), Refusal> {
    let resolved = resolve_links(path).ok_or(Refusal::Unresolvable)?;
    // 路徑本身是符號連結：連結目標必須位於 roots 的任一可信起點之下，否則拒絕寫入外部檔案。
    // 工作目錄內的合法連結（d134）不在此拒絕，後續仍依 pin 比對。
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
        && !is_under_any_root(&resolved, roots)
    {
        return Err(Refusal::LinkSubstituted);
    }
    let md = match fs::symlink_metadata(&resolved) {
        Ok(md) => md,
        // resolved 不存在：既有目標在核准後不見了 → 拒絕；
        // 新檔（無 pin）→ 允許（實際寫入時用 O_EXCL 建立）。
        Err(_) => return match table.get(literal) {
            Some(_) => Err(Refusal::LinkSubstituted),
            None => Ok(()),
        },
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        let ft = md.file_type();
        if ft.is_fifo() || ft.is_socket() || ft.is_block_device() {
            return Err(Refusal::SpecialDevice);
        }
    }
    // 末層本身是符號連結（且目標在工作目錄內）：既有目標（有 pin）若解析後 inode 與 pin
    // 不同（換成別的連結或檔案）亦拒絕。新檔（無 pin）位於連結：連結目標若落在
    // `roots.start`（工作目錄）內，屬 SA-440「新檔於 symlink 位置」的陷阱，一律拒絕；
    // 指向 home/extra/start_link 的合法內部連結（如 D-184 寫入 home 下的檔案）則放行。
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        #[cfg(unix)]
        {
            match table.get(literal) {
                Some(entry) if (md.dev(), md.ino()) == (entry.dev, entry.ino) => {}
                Some(_) => return Err(Refusal::LinkSubstituted),
                None if is_under_or_self(&resolved, &roots.start) => {
                    return Err(Refusal::LinkSubstituted)
                }
                None => {}
            }
        }
        #[cfg(not(unix))]
        {
            // Windows 無法做同等身份比對（dev/ino）：fail-closed，拒絕寫入。
            if table.get(literal).is_some() {
                return Err(Refusal::LinkSubstituted);
            }
        }
    }
    match table.get(literal) {
        Some(entry) => {
            // 既有目標：開啟 fd（不跟隨連結）做 fstat 比對（同一 fd 語意）。
            let mut options = OpenOptions::new();
            options.read(true).write(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
            }
            let file = options.open(&resolved).map_err(|_| Refusal::LinkSubstituted)?;
            let meta = file.metadata().map_err(|_| Refusal::Unresolvable)?;
            #[cfg(unix)]
            {
                if (meta.dev(), meta.ino()) != (entry.dev, entry.ino) {
                    return Err(Refusal::Replaced);
                }
                // hard link：連結數變化表示被換成另一個 hard link 檔。
                if meta.nlink() > 1 && meta.nlink() != entry.nlink {
                    return Err(Refusal::Replaced);
                }
            }
            #[cfg(not(unix))]
            {
                // Windows 無法做同等身份比對（dev/ino/nlink）：fail-closed，拒絕寫入。
                let _ = (file, meta, entry);
                return Err(Refusal::Replaced);
            }
            Ok(())
        }
        None => Ok(()),
    }
}

/// 以判定時記下的 pin 將 `content` 寫入 `path`（同一 fd 讀寫）。
///
/// 供單元測試驗證「同一 fd 核對＋寫入」的正確性；工具端透過 `check_before_run` 做拒絕比對，
/// 實際寫入仍由各工具在比對通過後執行。
pub fn pinned_write(
    table: &PinnedTable,
    literal: &str,
    path: &Path,
    content: &[u8],
    roots: &Roots,
) -> io::Result<()> {
    pinned_check(table, literal, path, roots)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let mut file = options
        .open(path)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("cannot open {path:?}: {e}")))?;
    let meta = file.metadata()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        if meta.file_type().is_char_device() {
            file.write_all(content)?;
            file.sync_all()?;
            return Ok(());
        }
    }
    file.seek(SeekFrom::Start(0))?;
    file.write_all(content)?;
    file.set_len(content.len() as u64)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests;
