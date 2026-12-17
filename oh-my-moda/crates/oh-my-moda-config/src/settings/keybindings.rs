//! keybindings.rs — 使用者自訂快捷鍵（REQ-078）。
//!
//! 解析 `~/.claude/keybindings.json`（settings.json 的 `keybindings` 區段），
//! 建立 O(1) 雜湊綁定索引，驗證保留鍵、未知 context/action、重複綁定；
//! 語義錯誤僅略過該 binding，並以警告逐條列出，不使整個檔案失效。
//!
//! 檔案結構（Claude Code parity）：
//!   { "$schema"?, "$docs"?, bindings: [{ context, bindings: { "<key>": "<action> | null" } }] }
//! `null` 值解除綁定；chords 以空白分隔（例如 `ctrl+k ctrl+x`）；
//! 修飾鍵 ctrl|control、shift、alt|opt|option|meta、cmd|command|super|win，
//! 以 `+` 連接，大小寫不敏感。

use serde::Deserialize;
use std::collections::HashMap;

/// keybindings 設定區段（頂層 `{ $schema?, $docs?, bindings: [...] }`）。
#[derive(Debug, Deserialize, Clone, Default)]
pub struct KeybindingsSettings {
    #[serde(rename = "$schema")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(rename = "$docs")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
    #[serde(default)]
    pub bindings: Vec<KeybindingContext>,
}

/// 單一 context 區塊：`{ "context": "Chat", "bindings": { "ctrl+e": "chat:externalEditor" } }`。
#[derive(Debug, Deserialize, Clone, Default)]
pub struct KeybindingContext {
    pub context: String,
    #[serde(default)]
    pub bindings: HashMap<String, BindingValue>,
}

/// 綁定值：動作字串，或 `null`（解除綁定）。
#[derive(Debug, Deserialize, Clone, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum BindingValue {
    Action(String),
    Null,
}

impl BindingValue {
    pub fn as_action(&self) -> Option<&str> {
        match self {
            BindingValue::Action(s) => Some(s),
            BindingValue::Null => None,
        }
    }
}

/// 解析後的動作：`namespace:action` 或 `command:<name>`。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Action {
    /// 內建動作，例如 `chat:submit`、`app:toggleTodos`。
    Namespaced { namespace: String, action: String },
    /// 動態綁定 slash 指令，例如 `command:compact`。
    Command(String),
}

impl Action {
    /// 解析原始字串為動作；格式不符（非 `namespace:action` 亦非 `command:<name>`）回傳 None。
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        if let Some(rest) = s.strip_prefix("command:") {
            if !rest.is_empty() {
                return Some(Action::Command(rest.to_string()));
            }
            return None;
        }
        if let Some((namespace, action)) = s.split_once(':') {
            if !namespace.is_empty() && !action.is_empty() {
                return Some(Action::Namespaced {
                    namespace: namespace.to_string(),
                    action: action.to_string(),
                });
            }
        }
        None
    }

    /// 該動作是否屬於已知白名單（未知 action 綁定會被跳過並警告）。
    pub fn is_known(&self) -> bool {
        match self {
            Action::Command(_) => true,
            Action::Namespaced { namespace, action } => {
                KNOWN_ACTIONS
                    .iter()
                    .any(|known| *known == format!("{namespace}:{action}"))
            }
        }
    }
}

/// 文件列出的已知 namespaced 動作（REQ-078 基於 Claude Code 官方文件）。
const KNOWN_ACTIONS: [&str; 16] = [
    "chat:submit",
    "chat:externalEditor",
    "app:toggleTodos",
    "app:focusChat",
    "global:toggleSidebar",
    "confirm:yes",
    "confirm:no",
    "select:next",
    "select:prev",
    "tabs:next",
    "tabs:prev",
    "help:open",
    "theme:picker",
    "model:picker",
    "effort:slider",
    "attachments:add",
];

/// 單一按鍵：修飾鍵旗標與主鍵。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeySeq {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool, // cmd / win
    pub key: String, // 特殊鍵名或單一字元（小寫）
}

/// 按鍵組（chord）：以空白分隔的連續按鍵（例如 `ctrl+k ctrl+x`）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chord(pub Vec<KeySeq>);

impl Chord {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// 索引中的單一綁定項目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingEntry {
    pub action: Action,
    /// true 表示綁定值為 null（解除綁定）。
    pub unbind: bool,
}

/// 保留鍵（不可重綁，以保留鍵行為為準；綁定時需在驗證警告中回報）。
/// Ctrl+C / Ctrl+D / Ctrl+M / Ctrl+[ / Ctrl+I / Ctrl+H / Caps Lock。
fn reserved_keys() -> Vec<KeySeq> {
    vec![
        KeySeq { ctrl: true, shift: false, alt: false, meta: false, key: "c".into() },
        KeySeq { ctrl: true, shift: false, alt: false, meta: false, key: "d".into() },
        KeySeq { ctrl: true, shift: false, alt: false, meta: false, key: "m".into() },
        // Ctrl+[ 即 Escape。
        KeySeq { ctrl: true, shift: false, alt: false, meta: false, key: "escape".into() },
        KeySeq { ctrl: true, shift: false, alt: false, meta: false, key: "i".into() },
        KeySeq { ctrl: true, shift: false, alt: false, meta: false, key: "h".into() },
        KeySeq { ctrl: false, shift: false, alt: false, meta: false, key: "caps_lock".into() },
    ]
}

/// 修飾鍵別名映射（小寫 → 旗標）。
fn modifier_flags(name: &str) -> Option<(bool, bool, bool, bool)> {
    let name = name.to_ascii_lowercase();
    match name.as_str() {
        "ctrl" | "control" => Some((true, false, false, false)),
        "shift" => Some((false, true, false, false)),
        "alt" | "opt" | "option" => Some((false, false, true, false)),
        "cmd" | "command" | "super" | "win" | "meta" => Some((false, false, false, true)),
        _ => None,
    }
}

/// 主鍵別名映射（小寫 → 標準鍵名）。
fn special_key(name: &str) -> Option<&'static str> {
    match name {
        "escape" | "esc" => Some("escape"),
        "enter" | "return" => Some("enter"),
        "tab" => Some("tab"),
        "space" => Some("space"),
        "backspace" | "delete" => Some("backspace"),
        "up" => Some("up"),
        "down" => Some("down"),
        "left" => Some("left"),
        "right" => Some("right"),
        "pageup" => Some("pageup"),
        "pagedown" => Some("pagedown"),
        "home" => Some("home"),
        "end" => Some("end"),
        "wheelup" => Some("wheelup"),
        "wheeldown" => Some("wheeldown"),
        "caps_lock" => Some("caps_lock"),
        _ => None,
    }
}

/// 偵測 `+` 旁是否有空白（例如 `ctrl+ k`），應被視為 chord 分隔並警告。
fn has_plus_space(input: &str) -> bool {
    input.contains("+ ") || input.contains(" +")
}

/// 解析單一按鍵段（可能含修飾鍵，以 `+` 連接），例如 `ctrl+k`、`shift+enter`、`f1`。
fn parse_key_segment(segment: &str) -> Result<KeySeq, String> {
    let trimmed = segment.trim();
    if trimmed.is_empty() {
        return Err("empty key segment".to_string());
    }
    let parts: Vec<&str> = trimmed.split('+').map(|p| p.trim()).collect();
    if parts.is_empty() {
        return Err(format!("invalid key segment: {segment}"));
    }
    let key_part = parts.last().unwrap();
    let key_name = key_part.to_ascii_lowercase();
    let (ctrl, shift, alt, meta) = parts[..parts.len() - 1]
        .iter()
        .try_fold((false, false, false, false), |(c, s, a, m), p| {
            modifier_flags(p).map(|(fc, fs, fa, fm)| (c || fc, s || fs, a || fa, m || fm))
        })
        .ok_or_else(|| format!("unknown modifier '{key_part}' in key segment '{segment}'"))?;
    let key = special_key(&key_name)
        .map(|s| s.to_string())
        .or_else(|| {
            if key_name.len() == 1 && key_name.is_ascii() {
                Some(key_name)
            } else {
                None
            }
        })
        .ok_or_else(|| format!("unknown key '{key_part}' in key segment '{segment}'"))?;
    Ok(KeySeq { ctrl, shift, alt, meta, key })
}

/// 解析按鍵字串為 Chord；空白分隔各擊，`+` 連接修飾鍵；錯誤時整個綁定應被忽略。
pub fn parse_key_sequence(input: &str) -> Result<Chord, String> {
    let segments: Vec<&str> = input.split_whitespace().collect();
    if segments.is_empty() {
        return Err("empty key sequence".to_string());
    }
    let mut seq = Vec::with_capacity(segments.len());
    for segment in segments {
        seq.push(parse_key_segment(segment)?);
    }
    Ok(Chord(seq))
}

/// 綁定建構過程中收集的驗證警告（由 debug 輸出逐條列出）。
#[derive(Debug, Clone, Default)]
pub struct KeybindingWarnings {
    pub reserved: Vec<String>,
    pub unknown_context: Vec<String>,
    pub unknown_action: Vec<String>,
    pub duplicate: Vec<String>,
    pub invalid_key: Vec<String>,
    pub malformed: Vec<String>,
}

/// O(1) 綁定索引：context → chord → 綁定項目。
#[derive(Debug, Clone, Default)]
pub struct KeybindingsIndex {
    by_context: HashMap<String, HashMap<Chord, BindingEntry>>,
    pub warnings: KeybindingWarnings,
}

impl KeybindingsIndex {
    /// 從 KeybindingsSettings 建構索引；語義錯誤僅略過該 binding，不使整檔失效（NFR-078-02）。
    pub fn build(settings: &KeybindingsSettings) -> Self {
        let mut by_context: HashMap<String, HashMap<Chord, BindingEntry>> = HashMap::new();
        let mut warnings = KeybindingWarnings::default();
        let reserved = reserved_keys();

        for ctx in &settings.bindings {
            let context = ctx.context.trim();
            if context.is_empty() {
                warnings.malformed.push("keybindings: 空的 context 已略過".into());
                continue;
            }
            // 未知 context：略過整個區塊，其餘生效（AC-078-05）。
            if !is_known_context(context) {
                warnings.unknown_context.push(format!("keybindings: 未知 context '{context}'，該區塊已略過"));
                continue;
            }
            let entry_map = by_context.entry(context.to_string()).or_default();
            for (raw_key, value) in &ctx.bindings {
                // AC-078-06：`+` 旁空白先發出警告，再正常化為 chord 解析（例如 `ctrl+ k` → `ctrl+k`）；
                // 警告必須在解析成功前發出，不可放在解析成功後（否則 `ctrl+ k` 會先因 invalid_key 略過，
                // 導致警告分支不可達）。
                let key_input = if has_plus_space(raw_key) {
                    warnings.malformed.push(format!(
                        "keybindings: context '{context}' 按鍵 '{raw_key}' 的 `+` 旁空白被解析為 chord 分隔（AC-078-06）"
                    ));
                    raw_key.replace("+ ", "+").replace(" +", "+")
                } else {
                    raw_key.to_string()
                };
                let key_seq = match parse_key_sequence(&key_input) {
                    Ok(seq) => seq,
                    Err(e) => {
                        warnings.invalid_key.push(format!(
                            "keybindings: context '{context}' 按鍵 '{raw_key}' 解析失敗（{e}），該綁定已略過"
                        ));
                        continue;
                    }
                };
                // 保留鍵檢查（單一鍵；chord 前綴如 ctrl+c x 不視為保留鍵衝突）。
                // 保留鍵不得被綁定：命中則僅保留警告，略過該綁定（AC-078-04）。
                if key_seq.0.len() == 1 && reserved.iter().any(|r| r == &key_seq.0[0]) {
                    warnings.reserved.push(format!(
                        "keybindings: context '{context}' 保留鍵 '{raw_key}' 不得重綁，以保留鍵行為為準（AC-078-04）"
                    ));
                    continue;
                }
                // 綁定值 null 即解除綁定（AC-078-02）。
                let (action, unbind) = match value.as_action() {
                    None => (Action::Command(String::new()), true),
                    Some(act) => match Action::parse(act) {
                        None => {
                            warnings.unknown_action.push(format!(
                                "keybindings: context '{context}' 按鍵 '{raw_key}' 動作 '{act}' 格式不符，已略過"
                            ));
                            continue;
                        }
                        Some(action) => {
                            if !action.is_known() {
                                warnings.unknown_action.push(format!(
                                    "keybindings: context '{context}' 按鍵 '{raw_key}' 未知動作 '{act}'，已略過"
                                ));
                                continue;
                            }
                            (action, false)
                        }
                    },
                };
                // 重複綁定警告（後者覆蓋）。
                if entry_map.contains_key(&key_seq) {
                    warnings.duplicate.push(format!(
                        "keybindings: context '{context}' 按鍵 '{raw_key}' 重複綁定，以最後一個為準"
                    ));
                }
                entry_map.insert(key_seq, BindingEntry { action, unbind });
            }
        }
        Self { by_context, warnings }
    }

    /// 列出所有 (context, chord, entry)，供 /keybindings --list 顯示。
    pub fn entries(&self) -> Vec<(String, Chord, BindingEntry)> {
        self.by_context
            .iter()
            .flat_map(|(context, map)| {
                map.iter()
                    .map(move |(chord, entry)| (context.clone(), chord.clone(), entry.clone()))
            })
            .collect()
    }

    /// 查詢指定 context 下的 chord 綁定（O(1) 雜湊查詢，NFR-078-01）。
    pub fn lookup(&self, context: &str, chord: &Chord) -> Option<&BindingEntry> {
        self.by_context.get(context)?.get(chord)
    }

    /// 所有 context 的綁定總數（供 /keybindings --list 顯示）。
    pub fn binding_count(&self) -> usize {
        self.by_context.values().map(|m| m.len()).sum()
    }
}

/// 文件列出的已知 context（REQ-078 基於 Claude Code 官方文件）。
fn is_known_context(context: &str) -> bool {
    matches!(
        context,
        "Global"
            | "Chat"
            | "Autocomplete"
            | "Settings"
            | "Confirmation"
            | "Tabs"
            | "Help"
            | "Transcript"
            | "HistorySearch"
            | "Task"
            | "ThemePicker"
            | "Attachments"
            | "Footer"
            | "MessageSelector"
            | "DiffDialog"
            | "DiffPanel"
            | "ModelPicker"
            | "EffortSlider"
            | "Select"
            | "Plugin"
            | "AbovePrompt"
            | "AbovePromptInput"
            | "AbovePromptSelect"
            | "Pane"
            | "PaneField"
            | "Agents"
            | "Scroll"
    )
}

#[cfg(test)]
mod tests;
