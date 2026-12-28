//! `CLAUDE_CODE_TOOL_MEMORY_LIMIT` 與 `CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE` 的解析（FR-191-10、11）。
//!
//! 純函式，不讀環境變數；呼叫端自行取值並在第一次使用時解析一次。

use std::collections::BTreeSet;

/// 上限設定的解析結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// `0`、`off`、`false`、`no`、`none`、空字串，或數值為 0（例如 `0M`）：不限制。
    Off,
    /// 位元組數，至少 1。
    Bytes(u64),
    /// 無法解析（含非數字、未知後綴、溢位）：忽略，視同未設定。
    Invalid,
}

/// 解析上限：位元組數，或接 `K`／`M`／`G`／`T`（1024 進位，大小寫皆可）。
pub fn limit(text: &str) -> Limit {
    let text = text.trim();
    if matches!(text.to_ascii_lowercase().as_str(), "" | "off" | "false" | "no" | "none") {
        return Limit::Off;
    }
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let (number, suffix) = text.split_at(digits);
    let Ok(number) = number.parse::<u64>() else { return Limit::Invalid };
    let unit: u64 = match suffix.to_ascii_lowercase().as_str() {
        "" => 1,
        "k" => 1 << 10,
        "m" => 1 << 20,
        "g" => 1 << 30,
        "t" => 1 << 40,
        _ => return Limit::Invalid,
    };
    match number.checked_mul(unit) {
        None => Limit::Invalid,
        Some(0) => Limit::Off,
        Some(bytes) => Limit::Bytes(bytes),
    }
}

/// 排除清單可指定的種類（FR-191-11）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Mcp,
    Lsp,
    Hooks,
    Plugin,
    Helper,
    Agent,
}

/// 所有可指定的種類；內建預設與 `all-new` 都排除全部。
pub const KINDS: [Kind; 6] = [Kind::Mcp, Kind::Lsp, Kind::Hooks, Kind::Plugin, Kind::Helper, Kind::Agent];

impl Kind {
    /// 設定值使用的名稱。
    pub fn name(self) -> &'static str {
        match self {
            Kind::Mcp => "mcp",
            Kind::Lsp => "lsp",
            Kind::Hooks => "hooks",
            Kind::Plugin => "plugin",
            Kind::Helper => "helper",
            Kind::Agent => "agent",
        }
    }

    fn from_name(name: &str) -> Option<Kind> {
        KINDS.into_iter().find(|kind| kind.name() == name)
    }
}

/// 被判斷是否排除的對象。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Kind(Kind),
    /// 權限閘門 hook 與其 MCP 伺服器：不論設定為何都排除，`none` 也不例外。
    PermissionGate,
}

/// 解析後的排除清單。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exclude {
    kinds: BTreeSet<Kind>,
    /// 無法辨識的名稱（忽略，呼叫端寫 debug log）。
    pub unknown: Vec<String>,
}

/// 解析排除清單。`None` 或空字串採內建預設（全部排除）。
/// `none` 不排除任何種類；`all-new` 排除全部；其他以逗號分隔的名稱各自加入。
pub fn exclude(text: Option<&str>) -> Exclude {
    let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
        return Exclude { kinds: KINDS.into_iter().collect(), unknown: Vec::new() };
    };
    let mut kinds = BTreeSet::new();
    let mut none = false;
    let mut unknown = Vec::new();
    for token in text.split(',').map(|t| t.trim().to_ascii_lowercase()).filter(|t| !t.is_empty()) {
        match token.as_str() {
            "none" => none = true,
            "all-new" => kinds.extend(KINDS),
            name => match Kind::from_name(name) {
                Some(kind) => {
                    kinds.insert(kind);
                }
                None => unknown.push(name.to_string()),
            },
        }
    }
    if none {
        kinds.clear();
    }
    Exclude { kinds, unknown }
}

impl Exclude {
    /// `target` 是否排除於上限之外。權限閘門恆為 `true`。
    pub fn excludes(&self, target: Target) -> bool {
        match target {
            Target::PermissionGate => true,
            Target::Kind(kind) => self.kinds.contains(&kind),
        }
    }

    /// 設定要求納入、但本版尚未納入上限的種類。這些種類不受限，呼叫端需寫 debug log，不可靜默當成已限制。
    pub fn requested_but_unlimited(&self) -> Vec<Kind> {
        KINDS.into_iter().filter(|kind| !self.kinds.contains(kind)).collect()
    }
}

#[cfg(test)]
mod tests;
