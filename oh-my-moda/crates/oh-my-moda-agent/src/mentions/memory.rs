//! SA-329（REQ-301 FR-301-07、AC-301-08）：附上檔案後，載入它所在子目錄的 `AGENTS.md`／`CLAUDE.md`。
//! 格式沿用 `claude_md::render_layer`。安全限制（lead 裁決）：實際路徑（符號連結解析後）不在會話目錄之下的記憶檔不載入；
//! 每個檔案都要過 `Access::readable`，只讀一般檔案，超過 256 KB 或不是 UTF-8 的不載入。

use super::access::Access;
use crate::claude_md::render_layer;
use oh_my_moda_model::traits::Generation;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

const NAMES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];
/// 單一記憶檔的上限（位元組）。
const MAX_BYTES: u64 = 256 * 1024;

/// 從會話目錄的下一層到 `file` 所在目錄，由外而內列出候選路徑；同一目錄內 `AGENTS.md` 在前。
/// `file` 不在會話目錄之下、相對路徑含 `..`，或 safe mode 時沒有候選。不讀檔。
pub fn candidates(file: &Path, cwd: &Path) -> Vec<PathBuf> {
    if oh_my_moda_config::safe_mode::active() || oh_my_moda_config::restricted::active() {
        return Vec::new();
    }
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

/// 讀出候選中可以附上的記憶檔。`cwd` 必須是已 `canonicalize` 的會話目錄。
/// 標記與去重用實際路徑（符號連結解析後），所以 `CLAUDE.md` 連到 `AGENTS.md` 只載入一次。
/// 回傳 (實際路徑, 附上的文字)。
pub fn read(candidates: &[PathBuf], cwd: &Path, access: &Access, loaded: &dyn Fn(&Path) -> bool) -> Vec<(PathBuf, String)> {
    let mut out: Vec<(PathBuf, String)> = Vec::new();
    for candidate in candidates {
        let Ok(real) = candidate.canonicalize() else { continue };
        if !real.starts_with(cwd) || loaded(&real) || out.iter().any(|(known, _)| *known == real) {
            continue;
        }
        if access.readable(candidate).is_none() || access.readable(&real).is_none() {
            continue;
        }
        // 先看種類再開檔：FIFO 開啟後會卡住。
        if !fs::metadata(&real).is_ok_and(|kind| kind.is_file()) {
            continue;
        }
        let Some(content) = read_capped(&real) else { continue };
        let name = candidate.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let tag = format!("subdirectory {name}");
        out.push((real.clone(), render_layer(&tag, &real, &content)));
    }
    out
}

/// 最多讀 `MAX_BYTES`；超過或不是 UTF-8 時傳回 `None`。只讀到上限加一個位元組，不先把整個檔案讀進記憶體。
fn read_capped(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_BYTES {
        return None;
    }
    String::from_utf8(bytes).ok()
}

/// 記憶檔的標記已在對話中（含 `--continue` 恢復的歷史）。
pub fn in_conversation(messages: &[Generation], path: &Path) -> bool {
    let marker = format!(": {} -->", path.display());
    messages.iter().any(|message| message.text.contains(&marker))
}

#[cfg(all(test, unix))]
mod tests;
