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

mod indentation;
mod naming;
pub mod prompt;
mod votes;

pub use indentation::detect_indentation;
pub use naming::detect_function_naming;

#[cfg(test)]
mod tests;
