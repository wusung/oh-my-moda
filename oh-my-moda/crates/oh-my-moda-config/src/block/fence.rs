//! 圍欄允許的路徑集合（REQ-172）：工作目錄、ommd 自用檔的讀取例外（FR-172-09）、
//! 本會話 scratchpad（OQ-9）與存檔的工具輸出（REQ-294 FR-294-07）。所有路徑都以 `resolve_path` 解析後的實際位置比對。

use std::path::{Path, PathBuf};

use crate::permission::path_within;
use crate::permission::resolve::resolve_path;

/// 使用者層設定目錄（`~/.claude`、`~/.ommd`）下維持可讀的項目；不含 settings 與憑證。
const READABLE: [&str; 7] = ["AGENTS.md", "CLAUDE.md", "agents", "commands", "plugins", "rules", "skills"];

/// 判斷所需的會話環境。
#[derive(Debug, Clone, Copy)]
pub struct BlockContext<'a> {
    pub cwd: &'a Path,
    pub home: Option<&'a Path>,
    pub memory_dir: Option<&'a Path>,
    /// 本會話的 scratchpad；停用時為 `None`（沒有豁免）。
    pub scratchpad: Option<&'a Path>,
    /// 本會話的 `tool-results`（已解析）；只在本次呼叫可讀取時提供（SA-314）。
    pub tool_results: Option<&'a Path>,
}

/// 允許存取的根目錄（已解析）。
#[derive(Debug, Clone)]
pub struct Fence {
    cwd: PathBuf,
    roots: Vec<PathBuf>,
}

impl Fence {
    /// 寫入：可寫的工作目錄＋scratchpad。
    pub(super) fn for_writes(ctx: &BlockContext) -> Self {
        Self::around(super::writable_directories(ctx.cwd), ctx)
    }

    fn around(mut roots: Vec<PathBuf>, ctx: &BlockContext) -> Self {
        roots.extend(ctx.scratchpad.and_then(|dir| scratchpad_root(dir, ctx.cwd)));
        Self { cwd: ctx.cwd.to_path_buf(), roots }
    }

    /// 讀取：工作目錄＋scratchpad＋ommd 自用檔＋存檔的工具輸出。
    pub(super) fn for_reads(ctx: &BlockContext) -> Self {
        let mut fence = Self::around(super::working_directories(ctx.cwd), ctx);
        fence.roots.extend(ctx.tool_results.map(Path::to_path_buf));
        for base in ctx.home.iter().flat_map(|h| [h.join(".claude"), h.join(".ommd")]) {
            fence.roots.extend(READABLE.iter().filter_map(|name| resolve_path(&base.join(name), ctx.cwd)));
        }
        fence
    }

    /// `resolved` 須為 `resolve_path` 的結果；以路徑元件為界（FR-172-15）。
    pub(super) fn contains(&self, resolved: &Path) -> bool {
        self.roots.iter().any(|root| path_within(resolved, root))
    }

    /// `path` 實際指向的位置是否在範圍內；無法解析時為 `false`（FR-172-14）。
    pub fn allows(&self, path: &Path) -> bool {
        resolve_path(path, &self.cwd).is_some_and(|resolved| self.contains(&resolved))
    }

    /// 僅供測試建立圍欄（不走設定載入；測試自行控管 `cwd` 與 `roots`）。
    pub fn for_testing(cwd: PathBuf, roots: Vec<PathBuf>) -> Self {
        Self { cwd, roots }
    }
}

/// 只解析上層目錄：scratchpad 本身若被換成連結，連結目標不因此獲得豁免。
fn scratchpad_root(dir: &Path, cwd: &Path) -> Option<PathBuf> {
    Some(resolve_path(dir.parent()?, cwd)?.join(dir.file_name()?))
}

/// glob 樣式中第一個萬用字元之前的路徑（FR-172-22 (a)）；沒有萬用字元時為整個樣式。
pub fn glob_root(pattern: &str) -> PathBuf {
    let literal = |c: &std::path::Component| !c.as_os_str().to_string_lossy().contains(['*', '?', '[']);
    Path::new(pattern).components().take_while(literal).collect()
}
