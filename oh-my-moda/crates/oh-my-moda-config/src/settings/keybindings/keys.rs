//! 按鍵字串正規化 (REQ-078 語法)：修飾鍵別名、特殊鍵別名、chord、保留鍵與終端機衝突。
//!
//! 正規化結果：小寫；修飾鍵依 `ctrl`、`alt`、`shift`、`cmd` 固定順序前置；chord 各段以單一空白連接。
//! 例：`Shift+Ctrl+K` → `ctrl+shift+k`；`ctrl+k  Ctrl+S` → `ctrl+k ctrl+s`；`Esc` → `escape`。

/// 合法修飾鍵拼法（不區分大小寫）→ 正規化名稱。依 Claude Code 文件：
/// `alt`/`opt`/`option`/`meta` 都是 Alt（macOS 為 Option）；`cmd`/`command`/`super`/`win` 是 Super。
const MODIFIERS: &[(&str, &str)] = &[
    ("alt", "alt"),
    ("cmd", "cmd"),
    ("command", "cmd"),
    ("control", "ctrl"),
    ("ctrl", "ctrl"),
    ("meta", "alt"),
    ("opt", "alt"),
    ("option", "alt"),
    ("shift", "shift"),
    ("super", "cmd"),
    ("win", "cmd"),
];

/// 正規化後修飾鍵的固定順序。
const MODIFIER_ORDER: &[&str] = &["ctrl", "alt", "shift", "cmd"];

/// 特殊鍵別名 → 正規化名稱。
const KEY_ALIASES: &[(&str, &str)] = &[
    ("caps_lock", "capslock"),
    ("esc", "escape"),
    ("return", "enter"),
];

/// 保留鍵，不得被綁定 (FR-078-05)。皆為正規化後形式。
pub const RESERVED_KEYS: &[&str] = &[
    "ctrl+c", "ctrl+d", "ctrl+m", "ctrl+[", "ctrl+i", "ctrl+h", "capslock",
];

/// 與終端機多工器／作業系統衝突的按鍵（僅提示，不阻擋）。
pub const TERMINAL_CONFLICTS: &[(&str, &str)] = &[
    ("ctrl+a", "GNU screen prefix"),
    ("ctrl+b", "tmux prefix (press twice to send)"),
    ("ctrl+z", "Unix process suspend (SIGTSTP)"),
];

/// 正規化整個按鍵字串（含 chord）。錯誤訊息描述被忽略的原因。
///
/// `+` 旁有空白（如 `ctrl+ k`）時，Claude Code 會讀成 `ctrl+` 與 `k` 的 chord，
/// 而沒有按鍵能單獨符合 `ctrl+`，該綁定永遠不會觸發；此處回報錯誤讓呼叫端略過並警告。
pub fn normalize_key(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("empty key".to_string());
    }
    if trimmed.contains("+ ") || trimmed.contains(" +") {
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        return Err(format!(
            "key '{trimmed}' parsed as chord {parts:?} (space next to '+'); \
             no keypress matches '{}' alone, so the binding never fires — remove the space",
            parts.first().copied().unwrap_or("")
        ));
    }
    let mut segments = Vec::new();
    for seg in trimmed.split_whitespace() {
        segments.push(normalize_segment(seg)?);
    }
    Ok(segments.join(" "))
}

/// 正規化單一擊鍵（`modifier+...+key`）。
fn normalize_segment(seg: &str) -> Result<String, String> {
    let tokens: Vec<&str> = seg.split('+').collect();
    let (key, mods) = tokens.split_last().expect("split yields at least one token");
    let mut found: Vec<&str> = Vec::new();
    for m in mods {
        let low = m.to_lowercase();
        if low.is_empty() {
            return Err(format!("empty modifier in key '{seg}'"));
        }
        match MODIFIERS.iter().find(|(name, _)| *name == low) {
            Some((_, norm)) => found.push(norm),
            None => return Err(format!("unknown modifier '{m}' in key '{seg}'")),
        }
    }
    if key.is_empty() {
        return Err(format!("empty key in segment '{seg}'"));
    }
    let mut key = key.to_lowercase();
    if let Some((_, norm)) = KEY_ALIASES.iter().find(|(alias, _)| *alias == key) {
        key = norm.to_string();
    }
    let mut out = String::new();
    for m in MODIFIER_ORDER.iter().filter(|m| found.contains(m)) {
        out.push_str(m);
        out.push('+');
    }
    out.push_str(&key);
    Ok(out)
}

/// 正規化後的按鍵（任一段）若為保留鍵，回傳該段。
pub fn reserved_in(key: &str) -> Option<&str> {
    key.split(' ').find(|seg| RESERVED_KEYS.contains(seg))
}

/// 正規化後按鍵的第一段若與終端機衝突，回傳說明。
pub fn terminal_conflict(key: &str) -> Option<&'static str> {
    let first = key.split(' ').next().unwrap_or("");
    TERMINAL_CONFLICTS
        .iter()
        .find(|(k, _)| *k == first)
        .map(|(_, why)| *why)
}

/// 正規化後的單擊是否為「無 Ctrl/Alt/Cmd 的可列印字元」(FR-078-08)。
/// 文字欄位聚焦時這類按鍵進入文字，不比對綁定；Shift+字母（大寫）也算可列印。
pub fn is_printable_unmodified(key: &str) -> bool {
    if key.contains(' ') {
        return false;
    }
    let base = match key.strip_prefix("shift+") {
        Some(rest) => rest,
        None => key,
    };
    if base.contains('+') && base.len() > 1 {
        return false; // 仍有 ctrl/alt/cmd
    }
    base == "space" || base.chars().count() == 1
}
