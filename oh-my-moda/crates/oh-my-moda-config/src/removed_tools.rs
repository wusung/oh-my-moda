//! D-182：已移除的 `fs` 工具。工具清單（`--tools`、settings `tools`、自訂代理的 `tools`）寫 `fs`
//! 時，換成功能相同的 Read、Write、Glob 並警告一次；這層相容保留一版後刪除。
//!
//! 只用於「要提供哪些工具」的清單。allow、deny、ask 規則與 `disallowedTools` 寫 `fs` 時不換算。

use std::sync::Once;

/// `fs` 的替代工具（ommd 內部名稱）。
const FS_REPLACEMENTS: [&str; 3] = ["read", "write", "glob"];

/// 工具清單中的這個名稱是否為已移除的 `fs`（不分大小寫）。
pub fn is_fs(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case("fs")
}

/// 把清單中的 `fs` 換成 `read`、`write`、`glob`，保留順序並去除重複；同一行程只警告一次。
/// 清單沒有 `fs` 時原樣傳回。
pub fn replace_fs(tools: &[String]) -> Vec<String> {
    static WARNED: Once = Once::new();
    let Some(replaced) = replaced(tools) else { return tools.to_vec() };
    WARNED.call_once(|| {
        eprintln!("Warning: the `fs` tool has been removed; tool lists that name it get Read, Write and Glob instead. Please list those tools directly.");
    });
    replaced
}

fn replaced(tools: &[String]) -> Option<Vec<String>> {
    if !tools.iter().any(|t| is_fs(t)) {
        return None;
    }
    let mut out: Vec<String> = Vec::new();
    for tool in tools {
        let names = if is_fs(tool) { FS_REPLACEMENTS.to_vec() } else { vec![tool.as_str()] };
        for name in names {
            if !out.iter().any(|t| t.eq_ignore_ascii_case(name)) {
                out.push(name.to_string());
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;
