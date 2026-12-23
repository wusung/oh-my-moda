//! 哪些設定層的 hook 會執行（D-177；REQ-167 FR-167-01～05、08、10、12）。
//!
//! 唯一的求值處是 [`evaluate`]。載入設定時在合併各層之前套用，`Settings::hooks` 只留下會執行的
//! hook，執行點不必再判斷；`/goal` 與載入警告也用同一個結果。
use super::layer_merge::FileLayer;
use super::{HooksSettings, Settings, hook_events, hook_types};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

const DISABLE_ALL: &str = "disableAllHooks";
const MANAGED_ONLY: &str = "allowManagedHooksOnly";
const NOT_BOOLEAN: &str = "必須是 true 或 false";

/// 單一設定檔的兩個鍵。
#[derive(Debug, Clone, Default)]
pub struct HookSwitches {
    disable_all: Option<bool>,
    /// `Err` 為不合法值的型別描述。只有 managed 層的值有作用。
    managed_only: Option<Result<bool, &'static str>>,
}

impl HookSwitches {
    pub(super) fn parse(obj: &Map<String, Value>) -> Self {
        Self {
            disable_all: obj.get(DISABLE_ALL).and_then(Value::as_bool),
            managed_only: obj.get(MANAGED_ONLY).map(|v| v.as_bool().ok_or_else(|| hook_types::describe(v))),
        }
    }
}

/// 限制 hook 只執行 managed 的鍵。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestrictedBy {
    AllowManagedHooksOnly,
    DisableAllHooks,
}

/// 會執行的 hook 範圍。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HookScope {
    #[default]
    All,
    ManagedOnly(RestrictedBy),
    /// managed 設定了 `disableAllHooks`。
    Disabled,
}

impl HookScope {
    fn runs(self, layer: &str) -> bool {
        match self {
            Self::All => true,
            Self::ManagedOnly(_) => layer == "managed",
            Self::Disabled => false,
        }
    }
}

/// 載入設定時的求值結果。
#[derive(Debug, Clone, Default)]
pub struct HookPolicy {
    scope: HookScope,
    startup_error: Option<String>,
}

impl HookPolicy {
    /// session 綁定的 hook 型功能（`/goal`）不可用時回傳原因。
    pub fn session_hooks_blocked(&self) -> Option<&'static str> {
        match self.scope {
            HookScope::All => None,
            HookScope::ManagedOnly(RestrictedBy::AllowManagedHooksOnly) => {
                Some("managed settings set allowManagedHooksOnly")
            }
            HookScope::ManagedOnly(RestrictedBy::DisableAllHooks) => Some("disableAllHooks is set"),
            HookScope::Disabled => Some("managed settings set disableAllHooks"),
        }
    }

    /// managed 的 `allowManagedHooksOnly` 不是布林時，啟動必須失敗（AC-167-07）。
    pub fn startup_error(&self) -> Option<&str> {
        self.startup_error.as_deref()
    }
}

/// 順序固定：managed `disableAllHooks` → `allowManagedHooksOnly` → 其他層的 `disableAllHooks`。
///
/// `others` 為（層, 值），低→高；取最高層有設定的值。專案層由 repo 控制，它的 `false` 視為未設定，
/// 不能重新開啟使用者關掉的 hook。不合法的 `allowManagedHooksOnly` 視為 `true`。
fn evaluate(managed: &HookSwitches, others: &[(&str, Option<bool>)]) -> HookScope {
    let mut set = others.iter().rev().filter_map(|(layer, value)| value.filter(|on| *on || *layer != "project"));
    if managed.disable_all == Some(true) {
        HookScope::Disabled
    } else if managed.managed_only.is_some_and(|v| v.unwrap_or(true)) {
        HookScope::ManagedOnly(RestrictedBy::AllowManagedHooksOnly)
    } else if set.next() == Some(true) {
        HookScope::ManagedOnly(RestrictedBy::DisableAllHooks)
    } else {
        HookScope::All
    }
}

struct HookFile {
    layer: String,
    path: PathBuf,
    switches: HookSwitches,
    hooks: HooksSettings,
}

/// 本次載入的設定檔中與 hook 有關的內容；加入順序為 managed，再來是其他層低→高。
#[derive(Default)]
pub(super) struct HookLayers(Vec<HookFile>);

impl HookLayers {
    pub(super) fn add(&mut self, layer: &str, path: &Path, settings: &Settings) {
        self.0.push(HookFile {
            layer: layer.to_string(),
            path: path.to_path_buf(),
            switches: settings.hook_switches.clone(),
            hooks: settings.hooks.clone(),
        });
    }

    /// 求值，並從合併前的兩層移除不會執行的 hook。警告只針對會執行的層：
    /// 被政策停用的 hook 不警告（FR-167-12），也不會擋下動作。
    pub(super) fn apply(
        self,
        managed: &mut Option<FileLayer>,
        file: &mut Option<FileLayer>,
        warnings: &mut Vec<String>,
    ) -> HookPolicy {
        let managed_file = self.0.iter().find(|f| f.layer == "managed");
        let switches = managed_file.map(|f| f.switches.clone()).unwrap_or_default();
        let others: Vec<_> =
            self.0.iter().filter(|f| f.layer != "managed").map(|f| (f.layer.as_str(), f.switches.disable_all)).collect();
        let scope = evaluate(&switches, &others);
        let startup_error = managed_file.and_then(|f| {
            let got = f.switches.managed_only?.err()?;
            Some(format!("managed settings 無效：{}：{MANAGED_ONLY} {NOT_BOOLEAN}（得到 {got}）", f.path.display()))
        });
        warnings.extend(startup_error.clone());
        for f in self.0.iter().filter(|f| scope.runs(&f.layer)) {
            warnings.extend(hook_events::unsupported_warnings(&f.path, &f.hooks)); // D-201
            warnings.extend(hook_types::unsupported_warnings(&f.path, &f.hooks)); // SA-341
        }
        for (layer, slot) in [("managed", managed), ("file", file)] {
            if let Some((_, _, settings, _)) = slot.as_mut().filter(|_| !scope.runs(layer)) {
                settings.hooks = HooksSettings::default();
            }
        }
        HookPolicy { scope, startup_error }
    }
}

/// 依事件合併 managed 與其他層的 hook，managed 在前。
pub(super) fn merge(file: &HooksSettings, managed: &HooksSettings) -> HooksSettings {
    let mut out = managed.clone();
    for (event, groups) in &file.hooks {
        out.hooks.entry(event.clone()).or_default().extend(groups.iter().cloned());
    }
    out
}

/// managed 的 `disableAllHooks` 不是布林時移除並回傳警告；同檔其他設定照常（同 Claude Code）。
pub(super) fn take_invalid_managed(path: &Path, obj: &mut Map<String, Value>) -> Option<String> {
    let got = hook_types::describe(obj.get(DISABLE_ALL).filter(|v| !v.is_boolean())?);
    obj.remove(DISABLE_ALL);
    Some(format!("managed settings：{}：{DISABLE_ALL} {NOT_BOOLEAN}（得到 {got}），已忽略這個鍵", path.display()))
}

/// 非 managed 檔的 `disableAllHooks` 不是布林時，移除同檔的 hooks 並記入 `failures`
/// （Claude Code 不採用整個檔）。移除的 hook 含 `guard_event` 時回傳鍵名，由呼叫端處理 `permissions`。
pub(super) fn drop_unusable(
    obj: &mut Map<String, Value>,
    guard_event: &str,
    failures: &mut Vec<String>,
) -> Option<String> {
    let got = hook_types::describe(obj.get(DISABLE_ALL).filter(|v| !v.is_boolean())?);
    failures.push(format!("{DISABLE_ALL}：{NOT_BOOLEAN}（得到 {got}），同檔的 hooks 不載入"));
    let guard = obj.remove("hooks")?.get(guard_event)?.as_array().is_some_and(|groups| !groups.is_empty());
    guard.then(|| DISABLE_ALL.to_string())
}

#[cfg(test)]
mod tests;
