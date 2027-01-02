//! 哪些設定層的 hook 會執行（D-177；REQ-167 FR-167-01～05、08、10、12）。
//!
//! 唯一的求值處是 [`evaluate`]。載入設定時在合併各層之前套用，`Settings::hooks` 只留下會執行的
//! hook，執行點不必再判斷；`/goal` 與載入警告也用同一個結果。
use super::layer_merge::FileLayer;
use super::{HooksSettings, ParsedSettings, Settings, hook_events, hook_shape, hook_types, interrupt_matcher, tool_matcher};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

const DISABLE_ALL: &str = "disableAllHooks";
const MANAGED_ONLY: &str = "allowManagedHooksOnly";
const NOT_BOOLEAN: &str = "必須是 true 或 false";
/// 不載入的 hooks 含 PreToolUse 時，加在失敗訊息的結尾；[`unguarded`] 以此辨識。
const UNGUARDED: &str = "；其中有 PreToolUse hook，修正前工具呼叫不放行（fail-closed）";

/// 設定值；`Err` 為不合法值的型別描述，不含內容。
type Switch = Option<Result<bool, &'static str>>;

/// 單一設定檔的兩個鍵。
#[derive(Debug, Clone, Default)]
pub struct HookSwitches {
    disable_all: Switch,
    /// 只有 managed 層的值有作用。
    managed_only: Switch,
}

impl HookSwitches {
    pub(super) fn parse(obj: &Map<String, Value>) -> Self {
        let switch = |key| obj.get(key).map(|v: &Value| v.as_bool().ok_or_else(|| hook_types::describe(v)));
        Self { disable_all: switch(DISABLE_ALL), managed_only: switch(MANAGED_ONLY) }
    }

    /// 第一個不合法的鍵與其值的型別。
    fn invalid(&self) -> Option<(&'static str, &'static str)> {
        [(DISABLE_ALL, self.disable_all), (MANAGED_ONLY, self.managed_only)]
            .into_iter()
            .find_map(|(key, value)| Some((key, value?.err()?)))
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
    /// 回傳 hook 執行範圍（供測試與外部檢查使用）。
    pub fn scope(&self) -> HookScope {
        self.scope
    }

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

    /// managed 的 `disableAllHooks` 或 `allowManagedHooksOnly` 不是布林時，啟動必須失敗（AC-167-07、14）。
    pub fn startup_error(&self) -> Option<&str> {
        self.startup_error.as_deref()
    }
}

/// 順序固定：managed `disableAllHooks` → `allowManagedHooksOnly` → 其他層的 `disableAllHooks`。
///
/// `others` 為（層, 值），低→高；取最高層有設定的值。專案層由 repo 控制，它的 `false` 視為未設定，
/// 不能重新開啟使用者關掉的 hook。managed 的值不合法時不能啟動；供不檢查的指令（如 `doctor`）使用的結果為：
/// `allowManagedHooksOnly` 視為 `true`，`disableAllHooks` 視為未設定（managed 的 hook 保留）。
/// `bare` 為 true 時（`--bare` 或 `OMMD_SIMPLE`/`CLAUDE_CODE_SIMPLE`），強制僅執行 managed hooks
///（FR-021-02），managed 的 `disableAllHooks` 仍優先。
fn evaluate(managed: &HookSwitches, others: &[(&str, Option<bool>)], bare: bool) -> HookScope {
    if bare {
        if managed.disable_all == Some(Ok(true)) {
            return HookScope::Disabled;
        }
        return HookScope::ManagedOnly(RestrictedBy::AllowManagedHooksOnly);
    }
    let mut set = others.iter().rev().filter_map(|(layer, value)| value.filter(|on| *on || *layer != "project"));
    if managed.disable_all == Some(Ok(true)) {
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
    skill_shell: super::skill_shell::Switch,
}

/// 本次載入的設定檔中與 hook、技能內嵌命令有關的內容；加入順序為 managed，再來是其他層低→高。
#[derive(Default)]
pub(super) struct HookLayers(Vec<HookFile>);

impl HookLayers {
    pub(super) fn add(&mut self, layer: &str, path: &Path, settings: &Settings) {
        self.0.push(HookFile {
            layer: layer.to_string(),
            path: path.to_path_buf(),
            switches: settings.hook_switches.clone(),
            hooks: settings.hooks.clone(),
            skill_shell: settings.skill_shell,
        });
    }

    /// 技能的內嵌命令是否停用（SA-331）。
    pub(super) fn skill_shell_disabled(&self, warnings: &mut Vec<String>) -> bool {
        let layers: Vec<_> = self.0.iter().map(|f| (f.layer.as_str(), f.path.as_path(), f.skill_shell)).collect();
        super::skill_shell::disabled(&layers, warnings)
    }

    /// 求值，並從合併前的兩層移除不會執行的 hook 與狀態列命令。警告只針對會執行的層：
    /// 被政策停用的 hook 不警告（FR-167-12），也不會擋下動作。
    pub(super) fn apply(
        self,
        managed: &mut Option<FileLayer>,
        file: &mut Option<FileLayer>,
        warnings: &mut Vec<String>,
        bare: bool,
    ) -> HookPolicy {
        let managed_file = self.0.iter().find(|f| f.layer == "managed");
        let switches = managed_file.map(|f| f.switches.clone()).unwrap_or_default();
        let others: Vec<_> = self
            .0
            .iter()
            .filter(|f| f.layer != "managed")
            .map(|f| (f.layer.as_str(), f.switches.disable_all.and_then(Result::ok)))
            .collect();
        let scope = evaluate(&switches, &others, bare);
        let startup_error = managed_file.and_then(|f| {
            let (key, got) = f.switches.invalid()?;
            Some(format!("managed settings 無效：{}：{key} {NOT_BOOLEAN}（得到 {got}）", f.path.display()))
        });
        warnings.extend(startup_error.clone());
        for f in self.0.iter().filter(|f| scope.runs(&f.layer)) {
            warnings.extend(hook_events::unsupported_warnings(&f.path, &f.hooks)); // D-201
            warnings.extend(hook_shape::missing_programs(&f.path, &f.hooks)); // SA-127
            let shown = super::layer_merge::shown_path(&f.path); // SA-127：timeout 警告逐檔附路徑
            warnings.extend(super::hook_command::timeout_warnings(&f.hooks).into_iter().map(|w| format!("{shown}：{w}")));
            warnings.extend(super::hook_command::condition_warnings(&f.hooks).into_iter().map(|w| format!("{shown}：{w}"))); // D-405
            warnings.extend(hook_types::unsupported_warnings(&f.path, &f.hooks)); // SA-341
            warnings.extend(interrupt_matcher::unknown_source_warnings(&f.path, &f.hooks)); // D-188
            warnings.extend(tool_matcher::unknown_tool_warnings(&f.path, &f.hooks)); // SA-346
        }
        // D-416：狀態列命令受同一組開關限制，但 `--bare` 不停用它（FR-167-14）
        let status_scope = evaluate(&switches, &others, false);
        for (layer, slot) in [("managed", managed), ("file", file)] {
            let Some((_, _, settings, _)) = slot.as_mut() else { continue };
            if !scope.runs(layer) {
                settings.hooks = HooksSettings::default();
            }
            if !status_scope.runs(layer) {
                settings.statusline = Default::default();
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

/// 解析 managed 檔。`disableAllHooks` 不是布林時啟動會失敗（[`HookPolicy::startup_error`]），
/// 所以不套用其他層「同檔 hooks 不載入」的處理，也不重複警告。
pub(super) fn parse_managed(mut obj: Map<String, Value>, path: &Path) -> ParsedSettings {
    let switches = HookSwitches::parse(&obj);
    if matches!(switches.disable_all, Some(Err(_))) {
        obj.remove(DISABLE_ALL);
    }
    let mut parsed = Settings::from_obj(obj, path);
    parsed.settings.hook_switches = switches;
    parsed
}

/// 非 managed 檔的 `disableAllHooks` 不是布林時，移除同檔的 hooks 並回傳失敗訊息；其他設定照常採用
/// （FR-167-08；Claude Code 不採用整個檔）。移除的 hook 含 `guard_event` 時，訊息標記為 [`unguarded`]。
pub(super) fn drop_unusable(obj: &mut Map<String, Value>, guard_event: &str) -> Option<String> {
    let got = hook_types::describe(obj.get(DISABLE_ALL).filter(|v| !v.is_boolean())?);
    let declared = |groups: &Value| !groups.is_null() && groups.as_array().is_none_or(|g| !g.is_empty());
    let guard = obj.remove("hooks").is_some_and(|hooks| hooks.get(guard_event).is_some_and(declared));
    let note = if guard { UNGUARDED } else { "" };
    Some(format!("{DISABLE_ALL}：{NOT_BOOLEAN}（得到 {got}），同檔的 hooks 不載入{note}"))
}

/// 該檔必須 fail-closed 時，回傳要向使用者顯示的來源：權限規則讀不到，或 PreToolUse hook 因
/// `disableAllHooks` 不合法而不載入。後者另指出鍵名。
pub(super) fn fail_closed_source(failures: &[String], path: &Path) -> Option<String> {
    if failures.iter().any(|f| unguarded(f)) {
        return Some(format!("{}：{DISABLE_ALL} {NOT_BOOLEAN}", path.display()));
    }
    let rules_lost = failures.iter().any(|f| f.starts_with("permissions：") || f.starts_with("sandbox："));
    rules_lost.then(|| path.display().to_string())
}

fn unguarded(failure: &str) -> bool {
    failure.starts_with(DISABLE_ALL) && failure.ends_with(UNGUARDED)
}

#[cfg(test)]
mod tests;
