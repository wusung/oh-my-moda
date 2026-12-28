//! SA-329（REQ-301 FR-301-05、06、08）：一則訊息要附上的全部內容，以及沒有附上的引用。

use super::access::Access;
use super::content::attach;
use super::{Places, find};
use crate::history::tokens_for_chars;
use std::collections::HashSet;
use std::path::PathBuf;

/// 權限不允許時的原因。檔案不存在時也相同，不透露檔案是否存在。
pub const BLOCKED: &str = "not allowed by permission settings";

/// 大小上限，單位是 token。
pub struct Limits {
    /// 單一檔案。
    pub file: u64,
    /// 附上內容的合計。
    pub total: u64,
}

#[derive(Debug)]
pub struct Collected {
    /// 要附上的文字，依引用的順序。
    pub attached: Vec<String>,
    /// 沒有附上的路徑與原因。
    pub skipped: Vec<(PathBuf, String)>,
    /// 訊息中的引用總數；大於 `MAX_MENTIONS` 時，超出的部分沒有處理。
    pub total: usize,
    /// `attached` 的估計大小。
    pub tokens: u64,
    /// 附上內容的檔案（不含目錄），供載入子目錄記憶檔。
    pub files: Vec<PathBuf>,
}

/// 讀取 `text` 引用的檔案與目錄。`text` 本身不變，由呼叫端照原樣送出。
/// 合計超過上限時立刻停止讀取並回傳錯誤，不會先讀完全部檔案。
pub fn collect(text: &str, places: &Places, access: &Access, limits: &Limits) -> anyhow::Result<Collected> {
    let found = find(text, places);
    let mut out = Collected { attached: Vec::new(), skipped: Vec::new(), total: found.total, tokens: 0, files: Vec::new() };
    let mut seen = HashSet::new();
    for mut mention in found.kept {
        let Some(path) = access.readable(&mention.path) else {
            out.skipped.push((mention.path, BLOCKED.to_string()));
            continue;
        };
        mention.path = path;
        // 不同寫法可能是同一個檔案，例如 `sub/../a.txt` 與 `a.txt`。
        if !seen.insert(mention.clone()) {
            continue;
        }
        match attach(&mention, limits.file, &|path| access.visible(path)) {
            Ok(text) => {
                out.tokens += tokens_for_chars(text.chars().count() as u64);
                out.attached.push(text);
                if !mention.path.is_dir() {
                    out.files.push(mention.path.clone());
                }
                if out.tokens > limits.total {
                    let kb = out.attached.iter().map(String::len).sum::<usize>() / 1024;
                    anyhow::bail!("Prompt is too long: the first {} files referenced with @ already add {kb} KB", out.attached.len());
                }
            }
            Err(reason) => out.skipped.push((mention.path, reason)),
        }
    }
    Ok(out)
}

#[cfg(all(test, unix))]
mod tests;
