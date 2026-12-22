//! 函式命名慣例偵測（REQ-242）。
//!
//! 支援 Rust `fn`、JavaScript／TypeScript `function` 與類別方法、Python `def`。
//! 宣告必須在行首（可帶修飾詞），避免把註解或字串裡的字樣當成宣告。

use std::sync::LazyLock;

use regex::Regex;

use super::votes::Votes;
use super::NamingConvention;

/// Rust `fn` 與 Python `def`。
static FN_OR_DEF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?m)^[ \t]*(?:(?:pub(?:\([^)]*\))?|default|const|async|unsafe|extern(?:[ \t]+"[^"]*")?)[ \t]+)*(?:fn|def)[ \t]+([A-Za-z_]\w*)\s*[(<\[]"#,
    )
    .expect("fn/def regex should compile")
});

/// JavaScript／TypeScript `function`（含 `export`、`async`、generator）。
static JS_FUNCTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^[ \t]*(?:(?:export|default|declare|async)[ \t]+)*function\b[ \t]*\*?[ \t]*([A-Za-z_$][\w$]*)\s*[(<]",
    )
    .expect("function regex should compile")
});

/// JavaScript／TypeScript 類別（或物件）方法：`name(參數)[: 型別] {`。
///
/// `if (…) {` 等控制流程也符合此形式，但關鍵字都是單一小寫單字，
/// `classify_name` 不會讓它們投票。
static JS_METHOD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^[ \t]*(?:(?:public|private|protected|static|override|async|get|set)[ \t]+)*\*?[ \t]*#?([A-Za-z_$][\w$]*)[ \t]*(?:<[^<>()]*>)?\([^()]*\)\s*(?::[^={};]+)?\{",
    )
    .expect("method regex should compile")
});

/// 偵測 `content` 中函式定義的命名慣例；無可判斷的函式或慣例分歧時回傳
/// `Unknown`。
pub fn detect_function_naming(content: &str) -> NamingConvention {
    naming_votes(content)
        .verdict(NamingConvention::Unknown)
        .unwrap_or(NamingConvention::Unknown)
}

/// 每個能判斷慣例的函式名稱投一票。
pub(super) fn naming_votes(content: &str) -> Votes<NamingConvention> {
    let mut votes = Votes::default();
    for captures in FN_OR_DEF.captures_iter(content) {
        if let Some(convention) = classify_name(&captures[1]) {
            votes.add(convention);
        }
    }
    for captures in JS_FUNCTION
        .captures_iter(content)
        .chain(JS_METHOD.captures_iter(content))
    {
        match classify_name(&captures[1]) {
            // PascalCase 在 JS／TS 是元件或建構函式，不代表一般函式的命名。
            None | Some(NamingConvention::PascalCase) => {}
            Some(convention) => votes.add(convention),
        }
    }
    votes
}

/// 將名稱分類為命名慣例；前後底線（`_private`、`__init__`）不影響分類。
///
/// 單一小寫單字（`add`）同時符合 `snake_case` 與 `camelCase`，不能當證據，
/// 與混用或全大寫的名稱一樣回傳 `None`。
fn classify_name(name: &str) -> Option<NamingConvention> {
    let name = name.trim_matches('_');
    let has_upper = name.chars().any(char::is_uppercase);
    let has_lower = name.chars().any(char::is_lowercase);
    match (name.contains('_'), has_upper, has_lower) {
        (true, false, true) => Some(NamingConvention::SnakeCase),
        (false, true, true) if name.starts_with(char::is_uppercase) => {
            Some(NamingConvention::PascalCase)
        }
        (false, true, true) => Some(NamingConvention::CamelCase),
        _ => None,
    }
}
