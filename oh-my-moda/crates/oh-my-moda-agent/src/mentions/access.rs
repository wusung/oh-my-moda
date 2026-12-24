//! SA-329（REQ-301 FR-301-06）：引用的讀取權限。
//! 引用視同使用者要求的 Read：不詢問，但 deny 規則與工作目錄圍欄照常適用；ask 規則視為不附。

use super::Places;
use oh_my_moda_config::block::Fence;
use oh_my_moda_config::path_rules::normalize::absolute;
use oh_my_moda_config::path_rules::{self, AccessKind, FileAccess, HiddenPaths, Roots};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::PermissionsSettings;
use std::path::{Path, PathBuf};

/// 一則訊息共用的權限判斷。
pub struct Access<'a> {
    permissions: &'a PermissionsSettings,
    cwd: &'a Path,
    roots: Roots,
    hidden: HiddenPaths,
    fence: Option<Fence>,
}

impl<'a> Access<'a> {
    /// `fence` 來自 `block::read_fence`；沒有限制時為 `None`。
    pub fn new(permissions: &'a PermissionsSettings, places: &Places<'a>, fence: Option<Fence>) -> Self {
        let roots = Roots::current(places.cwd, places.home);
        let hidden = HiddenPaths::new(permissions, &roots);
        Self { permissions, cwd: places.cwd, roots, hidden, fence }
    }

    /// 可以讀取時回傳要開啟的路徑。開檔必須用這個路徑，才會與判斷的是同一個檔案。
    pub fn readable(&self, path: &Path) -> Option<PathBuf> {
        let path = absolute(path.to_str()?, self.cwd, None);
        let open = path_rules::unresolvable(&path).is_none() && self.inside(&path) && !self.restricted(&path);
        open.then_some(path)
    }

    /// 目錄清單中可以出現的項目。
    pub fn visible(&self, path: &Path) -> bool {
        self.inside(path) && !self.hidden.hides(path)
    }

    fn inside(&self, path: &Path) -> bool {
        self.fence.as_ref().is_none_or(|fence| fence.allows(path))
    }

    /// 舊規則比對文字，所以絕對路徑與相對於目前目錄的寫法都要判斷。
    fn restricted(&self, path: &Path) -> bool {
        let relative = path.strip_prefix(self.cwd).ok();
        let mut texts = std::iter::once(path).chain(relative).map(Path::to_string_lossy);
        texts.any(|raw| {
            let access = FileAccess { kind: AccessKind::Read, raw: &raw, path };
            let decision = path_rules::evaluate(self.permissions, "Read", &access, &self.roots);
            matches!(decision, RuleDecision::Deny(_) | RuleDecision::Ask(_))
        })
    }
}
