//! 程式碼慣例偵測（REQ-242）。
//!
//! 偵測專案既有的程式碼風格（縮排型別與寬度、函式命名慣例），供 ommd 在建議
//! 程式碼變更時參考，使建議的變更盡量符合專案既有風格（FR-242-01）。
//!
//! 本模組**僅偵測，不自動修改任何檔案**（FR-242-02：格式化交由 hook 或使用者
//! 專門指令處理，絕不在建議變更時靜默重格式既有檔案，見 AC-242-03）。
//!
//! 偵測結果不明確時回傳 `Unknown`，由呼叫端決定是否詢問使用者，而不臆測
//! （FR-242-03，AC-242-03 的不確定處理）。

use std::collections::HashMap;

/// 縮排樣式。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IndentationStyle {
    /// 空白字元縮排，數值為每層縮排的空白數（例如 2 代表 2 空格縮排）。
    Spaces(usize),
    /// 制表字元（tab）縮排。
    Tabs,
    /// 無法可靠偵測（空檔、無縮排行、或各行縮排樣式不一致）。
    Unknown,
}

/// 函式命名慣例。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NamingConvention {
    /// `snake_case`（全小寫，單字間以底線分隔，例如 `add_numbers`）。
    SnakeCase,
    /// `camelCase`（首字小寫，其後單字大寫開頭，例如 `addNumbers`）。
    CamelCase,
    /// `PascalCase`（每個單字大寫開頭，例如 `AddNumbers`）。
    PascalCase,
    /// 無法可靠偵測。
    Unknown,
}

/// 偵測到的專案程式碼慣例。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CodeConventions {
    /// 縮排樣式。
    pub indentation: IndentationStyle,
    /// 函式命名慣例。
    pub naming: NamingConvention,
}

impl CodeConventions {
    /// 從單一檔案內容偵測程式碼慣例。
    pub fn detect(content: &str) -> Self {
        Self {
            indentation: detect_indentation(content),
            naming: detect_function_naming(content),
        }
    }

    /// 縮排寬度（空白數）；非空白縮排或無法偵測時回傳 `None`。
    pub fn indent_width(&self) -> Option<usize> {
        match self.indentation {
            IndentationStyle::Spaces(width) => Some(width),
            _ => None,
        }
    }

    /// 以人類可讀的文字描述偵測結果，供系統提示或除錯日誌使用。
    pub fn describe(&self) -> String {
        format!(
            "縮排：{}；函式命名：{}",
            match self.indentation {
                IndentationStyle::Spaces(w) => format!("{} 空格", w),
                IndentationStyle::Tabs => "tab".to_string(),
                IndentationStyle::Unknown => "未知".to_string(),
            },
            match self.naming {
                NamingConvention::SnakeCase => "snake_case".to_string(),
                NamingConvention::CamelCase => "camelCase".to_string(),
                NamingConvention::PascalCase => "PascalCase".to_string(),
                NamingConvention::Unknown => "未知".to_string(),
            },
        )
    }
}

/// 偵測 `content` 的縮排樣式。
///
/// 逐行檢查非空行的前導空白：以 tab 開頭歸類為 tab 縮排，以空白開頭則記錄
/// 空白數；取出現次數最多的空白數作為縮排寬度。無任何縮排行或樣式不一致
/// 時回傳 `Unknown`。
pub fn detect_indentation(content: &str) -> IndentationStyle {
    let mut space_counts: HashMap<usize, usize> = HashMap::new();
    let mut tab_lines = 0usize;
    let mut indented_lines = 0usize;

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let leading = leading_whitespace(line);
        match leading {
            LeadingWhitespace::Tabs(n) => {
                tab_lines += n;
                indented_lines += 1;
            }
            LeadingWhitespace::Spaces(n) => {
                if n > 0 {
                    *space_counts.entry(n).or_insert(0) += 1;
                    indented_lines += 1;
                }
            }
            LeadingWhitespace::None => {}
        }
    }

    if indented_lines == 0 {
        return IndentationStyle::Unknown;
    }

    // tab 縮排行佔多數時以 tab 為主。
    if tab_lines > 0 && tab_lines >= space_counts.values().sum::<usize>() {
        return IndentationStyle::Tabs;
    }

    // 取空白數眾數；若無空白縮排行則 Unknown。
    let (width, _) = space_counts
        .iter()
        .max_by_key(|&(_, &count)| count)
        .map(|(&w, &c)| (w, c))
        .unwrap_or((0, 0));
    if width == 0 {
        return IndentationStyle::Unknown;
    }
    IndentationStyle::Spaces(width)
}

/// 偵測 `content` 中函式定義的命名慣例。
///
/// 比對 `fn <name>(` 形式的函式定義，依名稱型別分類並取出現次數最多者。無
/// 函式定義或慣例不一致時回傳 `Unknown`。
pub fn detect_function_naming(content: &str) -> NamingConvention {
    let re = regex::Regex::new(r"fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(").expect("function regex should compile");
    let mut counts: HashMap<NamingConvention, usize> = HashMap::new();
    for cap in re.captures_iter(content) {
        let name = &cap[1];
        let convention = classify_name(name);
        *counts.entry(convention).or_insert(0) += 1;
    }
    if counts.is_empty() {
        return NamingConvention::Unknown;
    }
    let (convention, _) = counts
        .iter()
        .max_by_key(|&(_, &count)| count)
        .map(|(c, &n)| (c.clone(), n))
        .unwrap();
    convention
}

/// 前導空白的型別與長度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeadingWhitespace {
    Spaces(usize),
    Tabs(usize),
    None,
}

fn leading_whitespace(line: &str) -> LeadingWhitespace {
    let mut spaces = 0usize;
    let mut tabs = 0usize;
    for ch in line.chars() {
        match ch {
            ' ' => spaces += 1,
            '\t' => tabs += 1,
            _ => break,
        }
    }
    match (spaces, tabs) {
        (0, 0) => LeadingWhitespace::None,
        (_, 0) => LeadingWhitespace::Spaces(spaces),
        (0, _) => LeadingWhitespace::Tabs(tabs),
        (s, t) => {
            // 兩者皆有：取較長者為主導。
            if s >= t {
                LeadingWhitespace::Spaces(s)
            } else {
                LeadingWhitespace::Tabs(t)
            }
        }
    }
}

/// 將單一識別名稱分類為命名慣例。
///
/// 單一小寫單字（例如 `multiply`）也是合法的 `snake_case`。
fn classify_name(name: &str) -> NamingConvention {
    let has_upper = name.chars().any(|c| c.is_uppercase());
    let has_lower = name.chars().any(|c| c.is_lowercase());

    if !has_upper && has_lower {
        // 字母皆為小寫：視為 snake_case（單一單字亦然）。
        // 含底線時，不允許以底線開頭/結尾，亦不允許連續底線。
        if name.contains('_') {
            let bytes = name.as_bytes();
            if bytes[0] == b'_' || *bytes.last().unwrap() == b'_' || name.contains("__") {
                return NamingConvention::Unknown;
            }
        }
        return NamingConvention::SnakeCase;
    }
    if has_upper && has_lower {
        if name.chars().next().map_or(false, |c| c.is_uppercase()) {
            return NamingConvention::PascalCase;
        }
        return NamingConvention::CamelCase;
    }
    NamingConvention::Unknown
}

pub mod prompt;

#[cfg(test)]
mod tests;
