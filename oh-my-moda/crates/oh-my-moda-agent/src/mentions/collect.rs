//! SA-329（REQ-301 FR-301-05、06、08）：一則訊息要附上的全部內容，以及沒有附上的引用。

use super::access::Access;
use super::content::attach;
use super::{Places, find};
use std::collections::HashSet;
use std::path::PathBuf;

/// 權限不允許時的原因。檔案不存在時也相同，不透露檔案是否存在。
pub const BLOCKED: &str = "not allowed by permission settings";

#[derive(Debug)]
pub struct Collected {
    /// 要附上的文字，依引用的順序。
    pub attached: Vec<String>,
    /// 沒有附上的路徑與原因。
    pub skipped: Vec<(PathBuf, String)>,
    /// 訊息中的引用總數；大於 `MAX_MENTIONS` 時，超出的部分沒有處理。
    pub total: usize,
}

/// 讀取 `text` 引用的檔案與目錄。`text` 本身不變，由呼叫端照原樣送出。
pub fn collect(text: &str, places: &Places, access: &Access, max_tokens: u64) -> Collected {
    let found = find(text, places);
    let mut out = Collected { attached: Vec::new(), skipped: Vec::new(), total: found.total };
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
        match attach(&mention, max_tokens, &|path| access.visible(path)) {
            Ok(text) => out.attached.push(text),
            Err(reason) => out.skipped.push((mention.path, reason)),
        }
    }
    out
}

#[cfg(all(test, unix))]
mod tests;
