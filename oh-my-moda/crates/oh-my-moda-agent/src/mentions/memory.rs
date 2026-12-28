//! SA-329（REQ-301 FR-301-07、AC-301-08）：附上檔案後，載入它所在子目錄的 `AGENTS.md`／`CLAUDE.md`。
//! 格式沿用 `claude_md::render_layer`；每個路徑都要過 `Access::readable`，只讀一般檔案。

use super::access::Access;
use crate::claude_md::render_layer;
use oh_my_moda_model::traits::Generation;
use std::fs;
use std::path::{Component, Path, PathBuf};

const NAMES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];

/// 從會話目錄的下一層到 `file` 所在目錄，由外而內列出候選路徑；同一目錄內 `AGENTS.md` 在前。
/// `file` 不在會話目錄之下，或相對路徑含 `..` 時沒有候選。不讀檔。
pub fn candidates(file: &Path, cwd: &Path) -> Vec<PathBuf> {
    let Some(rel) = file.parent().and_then(|dir| dir.strip_prefix(cwd).ok()) else { return Vec::new() };
    if rel.components().any(|part| !matches!(part, Component::Normal(_))) {
        return Vec::new();
    }
    let mut dir = cwd.to_path_buf();
    let mut out = Vec::new();
    for part in rel.components() {
        dir.push(part);
        out.extend(NAMES.iter().map(|name| dir.join(name)));
    }
    out
}

/// 讀出候選中可以附上的記憶檔：權限允許、是一般檔案，且 `loaded` 為否。回傳 (路徑, 附上的文字)。
pub fn read(candidates: &[PathBuf], access: &Access, loaded: &dyn Fn(&Path) -> bool) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    for candidate in candidates {
        if loaded(candidate) {
            continue;
        }
        let Some(path) = access.readable(candidate) else { continue };
        if !fs::metadata(&path).is_ok_and(|kind| kind.is_file()) {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else { continue };
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let tag = format!("subdirectory {name}");
        out.push((path.clone(), render_layer(&tag, &path, &content)));
    }
    out
}

/// 記憶檔的標記已在對話中（含 `--continue` 恢復的歷史）。
pub fn in_conversation(messages: &[Generation], path: &Path) -> bool {
    let marker = format!(": {} -->", path.display());
    messages.iter().any(|message| message.text.contains(&marker))
}
