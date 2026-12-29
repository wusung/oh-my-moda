//! 設定列出的可寫路徑（`allowWrite`、附加目錄）是否開放（FR-073-21，D-237；比照 Claude Code）。
//!
//! 路徑本身或上層是符號連結，或是無法解析時不開放：連結可能是先前的命令換上的，跟著走就會開放錯誤的位置。
//! 其他命令照常執行。工作目錄與暫存目錄不在此列。

use super::Context;
use crate::tool::sandbox::credentials::Credentials;
use oh_my_moda_config::permission::resolve::Unresolved;
use oh_my_moda_config::terminal_chars::is_terminal_control;
use std::path::{Path, PathBuf};

/// 不開放的原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::tool::sandbox) enum Reason {
    /// 經過連結 `link`；整個路徑目前的實際位置是 `real`。
    Link { link: PathBuf, real: PathBuf },
    /// 附加目錄的實際位置已不是啟動時的位置。
    Moved { real: PathBuf },
    Unresolved(String),
}

/// 一個不開放的項目。
pub(in crate::tool::sandbox) struct Closed {
    /// 設定的寫法。
    text: String,
    /// 設定的位置（未解析）。
    path: PathBuf,
    /// 工作目錄換成實際位置後的 `path`。
    place: PathBuf,
    reason: Reason,
    /// 現在是連結、但已登記為不得是連結的位置。
    forbidden: Option<PathBuf>,
}

#[derive(Default)]
pub(in crate::tool::sandbox) struct Listed {
    pub open: Vec<PathBuf>,
    pub closed: Vec<Closed>,
}

/// 判定附加目錄與 `allowed`（`allowWrite` 的文字與位置），結果記在會話中。
pub(in crate::tool::sandbox) fn close(allowed: &[(String, PathBuf)], ctx: &Context) -> Listed {
    // 工作目錄本身可以經過連結，只檢查它以下的部分。
    let cwd = ctx.links.walk(ctx.cwd, ctx.cwd).map_or_else(|_| ctx.cwd.to_path_buf(), |walk| walk.path);
    let additional = ctx.additional.iter().map(|dir| (&dir.text, &dir.path, Some(dir.real.as_path())));
    let allowed = allowed.iter().map(|(text, path)| (text, path, None));
    let mut listed = Listed::default();
    for (text, path, fixed) in additional.chain(allowed) {
        let place = path.strip_prefix(ctx.cwd).map_or_else(|_| path.clone(), |rest| cwd.join(rest));
        let (now, forbidden) = examine(&place, fixed, ctx);
        match ctx.session.closed(path, now, ctx.loading) {
            None => listed.open.push(place),
            Some(reason) => listed.closed.push(Closed { text: text.clone(), path: path.clone(), place, reason, forbidden }),
        }
    }
    listed
}

/// 不開放 `place` 的原因，與其中不得是連結的位置。`fixed` 為附加目錄在啟動時的實際位置。
fn examine(place: &Path, fixed: Option<&Path>, ctx: &Context) -> (Option<Reason>, Option<PathBuf>) {
    match ctx.links.walk(place, ctx.cwd) {
        Ok(walk) => {
            let moved = fixed.is_some_and(|fixed| fixed != walk.path);
            let reason = match walk.links.into_iter().next() {
                Some((link, _)) => Some(Reason::Link { link, real: walk.path }),
                None => moved.then_some(Reason::Moved { real: walk.path }),
            };
            (reason, None)
        }
        Err(e) => {
            let reason = Reason::Unresolved(e.to_string());
            (Some(reason), if let Unresolved::Forbidden(path) = e { Some(path) } else { None })
        }
    }
}

impl Closed {
    /// 要登記的位置：不開放的路徑仍要登記，命令在途中換上的連結才會還原（D-226）。無法解析時沒有。
    pub fn root(&self, resolved: &mut dyn FnMut(&Path) -> anyhow::Result<PathBuf>) -> Option<PathBuf> {
        self.forbidden.clone().or_else(|| resolved(&self.place).ok())
    }

    fn message(&self) -> String {
        let shown = |text: &str| text.replace(|c: char| c.is_control() || is_terminal_control(c), "?");
        let path = |path: &Path| shown(&path.display().to_string());
        let what = format!("sandbox：設定列出的可寫路徑 {}", shown(&self.text));
        match &self.reason {
            Reason::Link { link, real } => format!(
                "{what} 經過符號連結 {}，沙箱內不開放寫入；它目前的實際位置是 {}。請先確認這個連結是自己建立的，再把設定改成實際路徑",
                path(link),
                path(real)
            ),
            Reason::Moved { real } => format!(
                "{what} 的實際位置在啟動後改變，沙箱內不開放寫入；它目前的實際位置是 {}。請先確認內容正確，再重新啟動 ommd",
                path(real)
            ),
            Reason::Unresolved(reason) => format!("{what} 無法解析（{}），沙箱內不開放寫入", shown(reason)),
        }
    }
}

impl Listed {
    /// 信任來源的可寫路徑不開放時，不得再以它開放憑證位置。經過連結的仍可讀；無法解析的兩者都去掉，否則命令會被拒絕。
    pub fn without_closed(&self, cred: &Credentials) -> Credentials {
        let find = |path: &Path| self.closed.iter().find(|item| item.path == path);
        let mut cred = cred.clone();
        cred.writable.retain(|item| find(&item.path).is_none());
        cred.reopened.retain(|item| !find(&item.path).is_some_and(|item| matches!(item.reason, Reason::Unresolved(_))));
        cred
    }

    /// 記下警告，每個項目每個會話一次。實際位置本來就可寫時不警告；載入設定時還不警告。
    pub fn warn(&self, writable: &[PathBuf], ctx: &Context) {
        if ctx.loading {
            return;
        }
        let covered = |real: &Path| writable.iter().any(|root| real.starts_with(root));
        for item in &self.closed {
            match &item.reason {
                Reason::Link { real, .. } | Reason::Moved { real } if covered(real) => {}
                _ => ctx.session.warn(&item.text, || item.message()),
            }
        }
    }
}

#[cfg(test)]
mod tests;
