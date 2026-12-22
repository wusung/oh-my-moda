//! 預設綁定與「有效綁定」(effective bindings) 合併 (REQ-078 FR-078-04、NFR-078-01／03)。
//!
//! 預設表來源：Claude Code keybindings 文件（2026-12 擷取），鍵為正規化形式。
//! 保留鍵（Ctrl+C／Ctrl+D 等）由解析器硬性處理，不在此表。
//! 優先序：保留鍵 > 使用者檔案 > 預設；使用者 `null` 移除該 (context, key) 的預設。

use super::{parse_action, Action, BindingBlock, KeybindingsFile, ValidationReport};
use std::collections::{BTreeMap, HashMap, HashSet};

/// 預設綁定 `(context, 正規化 key, action)`，依 context、key 字母序一行一筆。
pub const DEFAULT_BINDINGS: &[(&str, &str, &str)] = &[
    ("AbovePrompt", "enter", "abovePrompt:press"),
    ("AbovePrompt", "escape", "abovePrompt:leave"),
    ("AbovePrompt", "left", "abovePrompt:previous"),
    ("AbovePrompt", "right", "abovePrompt:next"),
    ("AbovePrompt", "shift+tab", "abovePrompt:previous"),
    ("AbovePrompt", "space", "abovePrompt:press"),
    ("AbovePrompt", "tab", "abovePrompt:next"),
    ("Agents", "alt+down", "agents:nextGroup"),
    ("Agents", "alt+up", "agents:previousGroup"),
    ("Agents", "ctrl+down", "agents:nextGroup"),
    ("Agents", "ctrl+f", "agents:find"),
    ("Agents", "ctrl+r", "agents:rename"),
    ("Agents", "ctrl+s", "agents:switchView"),
    ("Agents", "ctrl+t", "agents:togglePin"),
    ("Agents", "ctrl+up", "agents:previousGroup"),
    ("Attachments", "backspace", "attachments:remove"),
    ("Attachments", "delete", "attachments:remove"),
    ("Attachments", "down", "attachments:exit"),
    ("Attachments", "escape", "attachments:exit"),
    ("Attachments", "left", "attachments:previous"),
    ("Attachments", "right", "attachments:next"),
    ("Autocomplete", "down", "autocomplete:next"),
    ("Autocomplete", "escape", "autocomplete:dismiss"),
    ("Autocomplete", "tab", "autocomplete:accept"),
    ("Autocomplete", "up", "autocomplete:previous"),
    ("Chat", "alt+o", "chat:fastMode"),
    ("Chat", "alt+p", "chat:modelPicker"),
    ("Chat", "alt+t", "chat:thinkingToggle"),
    ("Chat", "alt+w", "chat:workflowKeywordToggle"),
    ("Chat", "cmd+k", "chat:clearScreen"),
    ("Chat", "ctrl+_", "chat:undo"),
    ("Chat", "ctrl+enter", "chat:sendNow"),
    ("Chat", "ctrl+g", "chat:externalEditor"),
    ("Chat", "ctrl+j", "chat:newline"),
    ("Chat", "ctrl+l", "chat:clearInput"),
    ("Chat", "ctrl+s", "chat:stash"),
    ("Chat", "ctrl+shift+-", "chat:undo"),
    ("Chat", "ctrl+v", "chat:imagePaste"),
    ("Chat", "ctrl+x ctrl+a", "abovePrompt:toggle"),
    ("Chat", "ctrl+x ctrl+e", "chat:externalEditor"),
    ("Chat", "ctrl+x ctrl+k", "chat:killAgents"),
    ("Chat", "ctrl+x ctrl+s", "chat:sendNow"),
    ("Chat", "ctrl+x enter", "chat:queueSubmit"),
    ("Chat", "ctrl+x tab", "abovePrompt:focus"),
    ("Chat", "enter", "chat:submit"),
    ("Chat", "escape", "chat:cancel"),
    ("Chat", "shift+tab", "chat:cycleMode"),
    ("Confirmation", "down", "confirm:next"),
    ("Confirmation", "enter", "confirm:yes"),
    ("Confirmation", "escape", "confirm:no"),
    ("Confirmation", "shift+tab", "confirm:cycleMode"),
    ("Confirmation", "space", "confirm:toggle"),
    ("Confirmation", "tab", "confirm:nextField"),
    ("Confirmation", "up", "confirm:previous"),
    ("DiffDialog", "down", "diff:nextFile"),
    ("DiffDialog", "end", "scroll:bottom"),
    ("DiffDialog", "escape", "diff:dismiss"),
    ("DiffDialog", "g", "scroll:top"),
    ("DiffDialog", "home", "scroll:top"),
    ("DiffDialog", "j", "diff:nextFile"),
    ("DiffDialog", "k", "diff:previousFile"),
    ("DiffDialog", "left", "diff:previousSource"),
    ("DiffDialog", "pagedown", "scroll:pageDown"),
    ("DiffDialog", "pageup", "scroll:pageUp"),
    ("DiffDialog", "right", "diff:nextSource"),
    ("DiffDialog", "shift+g", "scroll:bottom"),
    ("DiffDialog", "space", "scroll:fullPageDown"),
    ("DiffDialog", "up", "diff:previousFile"),
    ("DiffPanel", "ctrl+x b", "app:cycleDiffBase"),
    ("EffortSlider", "left", "effortSlider:decreaseEffort"),
    ("EffortSlider", "right", "effortSlider:increaseEffort"),
    ("EffortSlider", "s", "effortSlider:thisSessionOnly"),
    ("EffortSlider", "tab", "effortSlider:toggleUltracode"),
    ("Footer", "ctrl+n", "footer:down"),
    ("Footer", "ctrl+p", "footer:up"),
    ("Footer", "down", "footer:down"),
    ("Footer", "enter", "footer:openSelected"),
    ("Footer", "escape", "footer:clearSelection"),
    ("Footer", "left", "footer:previous"),
    ("Footer", "right", "footer:next"),
    ("Footer", "up", "footer:up"),
    ("Footer", "x", "footer:close"),
    ("Global", "alt+down", "app:diffFileListDown"),
    ("Global", "alt+up", "app:diffFileListUp"),
    ("Global", "ctrl+]", "app:openArtifact"),
    ("Global", "ctrl+down", "app:diffFileListDown"),
    ("Global", "ctrl+o", "app:toggleTranscript"),
    ("Global", "ctrl+r", "history:search"),
    ("Global", "ctrl+t", "app:toggleTodos"),
    ("Global", "ctrl+up", "app:diffFileListUp"),
    ("Global", "down", "history:next"),
    ("Global", "up", "history:previous"),
    ("Help", "escape", "help:dismiss"),
    ("HistorySearch", "ctrl+r", "historySearch:next"),
    ("HistorySearch", "ctrl+s", "historySearch:cycleScope"),
    ("HistorySearch", "enter", "historySearch:execute"),
    ("HistorySearch", "escape", "historySearch:accept"),
    ("HistorySearch", "tab", "historySearch:accept"),
    ("ModelPicker", "left", "modelPicker:decreaseEffort"),
    ("ModelPicker", "right", "modelPicker:increaseEffort"),
    ("ModelPicker", "s", "modelPicker:thisSessionOnly"),
    ("Pane", "ctrl+x down", "pane:shrink"),
    ("Pane", "ctrl+x left", "pane:grow"),
    ("Pane", "ctrl+x right", "pane:shrink"),
    ("Pane", "ctrl+x up", "pane:grow"),
    ("Pane", "ctrl+x x", "pane:close"),
    ("Pane", "down", "pane:scrollDown"),
    ("Pane", "end", "pane:bottom"),
    ("Pane", "home", "pane:top"),
    ("Pane", "pagedown", "pane:pageDown"),
    ("Pane", "pageup", "pane:pageUp"),
    ("Pane", "up", "pane:scrollUp"),
    ("PaneField", "ctrl+x x", "pane:close"),
    ("PermissionPrompt", "ctrl+x ctrl+r", "permissionPrompt:reportUnwanted"),
    ("PermissionPrompt", "ctrl+x o", "permissionPrompt:allowBlockedOnce"),
    ("PermissionPrompt", "ctrl+x r", "permissionPrompt:reportUnwanted"),
    ("PermissionPrompt", "ctrl+x y", "permissionPrompt:allowBlocked"),
    ("Plugin", "f", "plugin:favorite"),
    ("Plugin", "i", "plugin:install"),
    ("Plugin", "space", "plugin:toggle"),
    ("Scroll", "cmd+c", "selection:copy"),
    ("Scroll", "ctrl+]", "selection:openLink"),
    ("Scroll", "ctrl+end", "scroll:bottom"),
    ("Scroll", "ctrl+home", "scroll:top"),
    ("Scroll", "ctrl+shift+c", "selection:copy"),
    ("Scroll", "pagedown", "scroll:pageDown"),
    ("Scroll", "pageup", "scroll:pageUp"),
    ("Scroll", "shift+down", "selection:extendDown"),
    ("Scroll", "shift+end", "selection:extendLineEnd"),
    ("Scroll", "shift+home", "selection:extendLineStart"),
    ("Scroll", "shift+left", "selection:extendLeft"),
    ("Scroll", "shift+right", "selection:extendRight"),
    ("Scroll", "shift+up", "selection:extendUp"),
    ("Scroll", "wheeldown", "scroll:lineDown"),
    ("Scroll", "wheelup", "scroll:lineUp"),
    ("Select", "ctrl+n", "select:next"),
    ("Select", "ctrl+p", "select:previous"),
    ("Select", "down", "select:next"),
    ("Select", "end", "select:last"),
    ("Select", "enter", "select:accept"),
    ("Select", "escape", "select:cancel"),
    ("Select", "home", "select:first"),
    ("Select", "j", "select:next"),
    ("Select", "k", "select:previous"),
    ("Select", "pagedown", "select:pageDown"),
    ("Select", "pageup", "select:pageUp"),
    ("Select", "up", "select:previous"),
    ("Settings", "/", "settings:search"),
    ("Settings", "d", "settings:periodDay"),
    ("Settings", "enter", "select:accept"),
    ("Settings", "escape", "confirm:no"),
    ("Settings", "f", "settings:fixUsage"),
    ("Settings", "r", "settings:retry"),
    ("Settings", "space", "select:accept"),
    ("Settings", "t", "settings:sortByTokens"),
    ("Settings", "w", "settings:periodWeek"),
    ("Tabs", "left", "tabs:previous"),
    ("Tabs", "right", "tabs:next"),
    ("Tabs", "shift+tab", "tabs:previous"),
    ("Tabs", "tab", "tabs:next"),
    ("Task", "ctrl+b", "task:background"),
    ("Task", "ctrl+x ctrl+b", "task:background"),
    ("ThemePicker", "ctrl+e", "theme:editCustom"),
    ("ThemePicker", "ctrl+t", "theme:toggleSyntaxHighlighting"),
    ("Transcript", "ctrl+e", "transcript:toggleShowAll"),
    ("Transcript", "escape", "transcript:exit"),
    ("Transcript", "q", "transcript:exit"),
];

/// 預設綁定以檔案格式呈現（依 context 分組）。
pub fn default_keybindings() -> KeybindingsFile {
    let mut grouped: BTreeMap<&str, BTreeMap<String, Option<String>>> = BTreeMap::new();
    for (ctx, key, action) in DEFAULT_BINDINGS {
        grouped
            .entry(ctx)
            .or_default()
            .insert(key.to_string(), Some(action.to_string()));
    }
    KeybindingsFile {
        bindings: grouped
            .into_iter()
            .map(|(ctx, bindings)| BindingBlock { context: ctx.to_string(), bindings })
            .collect(),
        ..Default::default()
    }
}

/// 合併後的有效綁定：O(1) 查詢 `(context, key) -> action`，另含 chord 前綴索引 (NFR-078-01)。
#[derive(Debug, Clone, Default)]
pub struct EffectiveBindings {
    map: HashMap<(String, String), Action>,
    prefixes: HashSet<(String, String)>,
}

impl EffectiveBindings {
    /// 僅預設綁定。
    pub fn defaults() -> Self {
        Self::from_report(&ValidationReport::default())
    }

    /// 預設綁定，套用使用者 `null` 解除與使用者覆寫（使用者優先）。
    pub fn from_report(report: &ValidationReport) -> Self {
        let mut map = HashMap::new();
        for (ctx, key, action) in DEFAULT_BINDINGS {
            let action = parse_action(action).expect("default action is well-formed");
            map.insert((ctx.to_string(), key.to_string()), action);
        }
        for unbound in &report.unbound {
            map.remove(unbound);
        }
        for (k, action) in &report.index {
            map.insert(k.clone(), action.clone());
        }
        let mut prefixes = HashSet::new();
        for (ctx, key) in map.keys() {
            let segs: Vec<&str> = key.split(' ').collect();
            for n in 1..segs.len() {
                prefixes.insert((ctx.clone(), segs[..n].join(" ")));
            }
        }
        Self { map, prefixes }
    }

    /// 查詢 `(context, 正規化 key)` 的動作。
    pub fn get(&self, context: &str, key: &str) -> Option<&Action> {
        self.map.get(&(context.to_string(), key.to_string()))
    }

    /// `key` 是否為該 context 中某個 chord 的前綴（按下後進入 chord 等待）。
    pub fn is_prefix(&self, context: &str, key: &str) -> bool {
        self.prefixes.contains(&(context.to_string(), key.to_string()))
    }

    /// 有效綁定數。
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// 是否沒有任何綁定。
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}
