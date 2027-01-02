//! 家目錄內的 shell 啟動檔：這些檔案會在沙箱外以 bash/zsh/sh/fish 執行或載入，
//! 所以沙箱內不得改寫。只有來自信任來源（使用者層、`--settings`、managed）且
//! 路徑「等於」該檔的 `allowWrite` 才放行；目錄涵蓋、附加目錄、專案層與 local
//! 層不算。不論檔案是否存在，只要家目錄可寫就保護（並以佔位擋住不存在的檔）。

use super::Mark;
use oh_my_moda_config::permission::normalize_path;
use std::path::{Path, PathBuf};

/// 受保護的啟動檔：相對家目錄的路徑與佔位種類，字母序，一行一筆。
///
/// `.bash_profile` / `.bash_login` 使用可 source 回 `.profile` 的內容，避免 bash login
/// shell 因檔案為空或註解而跳過 `~/.profile`（見 placeholder.rs 與 shells.txt 證據）。
const STARTUP: [(&str, Mark); 9] = [
    (".bash_login", Mark::BashLogin),
    (".bash_profile", Mark::BashProfile),
    (".bashrc", Mark::GitComment),
    (".config/fish/config.fish", Mark::GitComment),
    (".profile", Mark::GitComment),
    (".zlogin", Mark::GitComment),
    (".zprofile", Mark::GitComment),
    (".zshenv", Mark::GitComment),
    (".zshrc", Mark::GitComment),
];

/// 家目錄下會被沙箱內 shell 執行或載入的啟動檔（未解析路徑，相對於 `home`）。
pub(super) fn startup_files(home: &Path) -> Vec<(PathBuf, Mark)> {
    STARTUP
        .iter()
        .map(|(name, mark)| (home.join(name), *mark))
        .collect()
}

/// 加入家目錄啟動檔保護，並放行信任來源明列的檔案。
///
/// - `home`：命令的 `HOME`（`None` 時不保護）。
/// - `cwd`：用來 `normalize_path` 信任來源的 `allowWrite` 文字。
/// - `writable`：僅位於可寫範圍之下的啟動檔才處理（家目錄不可寫時不保護，不佔位）。
/// - `trusted`：信任來源的 `filesystem.allowWrite` 文字（未解析）。
/// - `listed_open`：經 `allowWrite` 解析後開放的位置。
/// - `resolve`：解析符號連結（登記連結）。
///
/// 回傳要加入 `protected_ro` 的路徑，與對應的佔位種類。
/// marks 照常登記（即使放行），以便同時列於 `denyWrite` 時仍用啟動檔佔位而非 JSON 佔位。
pub(super) fn protected(
    home: Option<&Path>,
    cwd: &Path,
    writable: &[PathBuf],
    trusted: &[String],
    listed_open: &[PathBuf],
    resolve: &mut dyn FnMut(&Path) -> anyhow::Result<PathBuf>,
) -> anyhow::Result<(Vec<PathBuf>, Vec<(PathBuf, Mark)>, Vec<PathBuf>)> {
    let Some(home) = home else { return Ok((Vec::new(), Vec::new(), Vec::new())) };
    let mut paths = Vec::new();
    let mut marks = Vec::new();
    let mut released = Vec::new();
    for (name, mark) in STARTUP {
        let key = home.join(name);
        let resolved = resolve(key.as_path())?;
        // 家目錄不可寫時不保護此檔。
        if !writable.iter().any(|w| resolved.starts_with(w)) {
            continue;
        }
        // 放行條件：信任來源明列該檔（經 normalize_path 後等於 home/<名>），且解析後
        // 路徑位於 listed.open 內（經過符號連結者不放行）。
        let allow = trusted.iter().any(|text| normalize_path(text, cwd, Some(home)) == key)
            && listed_open.iter().any(|root| resolved.starts_with(root));
        marks.push((resolved.clone(), mark));
        if allow {
            released.push(resolved); // 從 protected_ro 移除（protected() 的 EXISTING 也可能已加入）
            continue; // 從 startup_ro 移除（marks 保留）
        }
        paths.push(resolved);
    }
    Ok((paths, marks, released))
}

#[cfg(test)]
mod tests;
