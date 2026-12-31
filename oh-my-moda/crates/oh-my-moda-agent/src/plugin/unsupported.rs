//! 外掛附的元件中，ommd 尚未載入的種類（REQ-333 FR-333-01、02）。
//!
//! 每批完成後，從 [`counts`] 移除對應種類即移除警告。輸出風格目前未由外掛載入（`load_output_styles` 未接收外掛目錄），故列入。
//! [`present`] 是 FR-333-02 的判定：含任一種 CC 支援的元件即可安裝、載入與驗證；與 REQ-311 FR-311-02 共用。

use super::{hooks, mcp};
use super::layout::manifests;
use oh_my_moda_config::printable::is_unprintable;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// 未支援的元件種類與數量，順序固定；數量為 0 的種類不列出。
pub(super) fn counts(root: &Path) -> Vec<(&'static str, usize)> {
    [
        ("MCP servers", keyed(root, ".mcp.json", "mcpServers")),
        ("LSP servers", keyed(root, ".lsp.json", "lspServers")),
        ("agents", listed(root, "agents", "agents")),
        ("commands", listed(root, "commands", "commands")),
        ("monitors", monitors(root)),
        ("output styles", output_styles(root)),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .collect()
}

/// 外掛含有任一種 CC 支援的元件（技能以外的 hook，或任一未支援的元件，含輸出風格）。
pub(super) fn present(root: &Path) -> bool {
    hooks::present(root) || mcp::present(root) || !counts(root).is_empty()
}

/// 未支援元件的警告（單行）；沒有未支援元件時回傳 `None`。`name` 為外掛名稱。
pub(super) fn warning(root: &Path, name: &str) -> Option<String> {
    let list = counts(root);
    if list.is_empty() {
        return None;
    }
    let name: String = name.chars().filter(|c| !is_unprintable(*c)).collect();
    let items: Vec<String> = list.iter().map(|(kind, n)| format!("{kind} {n}")).collect();
    Some(format!(
        "plugin \"{name}\": ommd does not load these components yet, so they will not work: {}.",
        items.join(", ")
    ))
}

/// 預設檔與 manifest 以 `key` 宣告的伺服器名稱數；同名只計一次（REQ-333 M2）。
fn keyed(root: &Path, file: &str, key: &str) -> usize {
    json_sources(root, file, key)
        .iter()
        .filter_map(|v| v.get(key).unwrap_or(v).as_object())
        .flat_map(|m| m.keys().cloned())
        .collect::<BTreeSet<_>>()
        .len()
}

/// 代理與命令：manifest 宣告時以宣告為準且不再掃描目錄（REQ-333 G2、G7），否則計 `dir` 下的 `.md`。
fn listed(root: &Path, dir: &str, key: &str) -> usize {
    match manifests(root).find_map(|m| m.get(key).filter(|v| !v.is_null()).cloned()) {
        Some(Value::Array(entries)) => entries.len(),
        Some(Value::Object(map)) => map.len(),
        Some(_) => 1,
        None => count_md(&root.join(dir)),
    }
}

/// 輸出風格：預設 `output-styles/` 與 manifest `outputStyles`（路徑或路徑陣列）的 `.md` 檔取聯集，同一檔只計一次。
fn output_styles(root: &Path) -> usize {
    let mut files = BTreeSet::new();
    collect_md(root, &root.join("output-styles"), &mut files);
    let declared = manifests(root).find_map(|m| m.get("outputStyles").filter(|v| !v.is_null()).cloned());
    let paths: Vec<String> = match declared {
        Some(Value::String(path)) => vec![path],
        Some(Value::Array(items)) => items.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
        _ => Vec::new(),
    };
    for rel in paths {
        collect_md(root, &root.join(rel), &mut files);
    }
    files.len()
}

fn monitors(root: &Path) -> usize {
    json_sources(root, "monitors/monitors.json", "monitors")
        .iter()
        .map(|v| v.as_array().map_or(1, Vec::len))
        .sum()
}

/// 預設檔與 manifest 以 `key` 宣告的 JSON 來源（路徑、行內值，或兩者的陣列）；路徑離開外掛時略過。
fn json_sources(root: &Path, file: &str, key: &str) -> Vec<Value> {
    let mut out: Vec<Value> = read_inside(root, file).into_iter().collect();
    let declared = manifests(root).find_map(|m| m.get(key).filter(|v| !v.is_null()).cloned());
    let entries = match declared {
        Some(Value::Array(entries)) => entries,
        other => other.into_iter().collect(),
    };
    for entry in entries {
        match entry {
            Value::String(path) => out.extend(read_inside(root, &path)),
            inline => out.push(inline),
        }
    }
    out
}

/// 讀取外掛內的 JSON 檔；不存在、離開外掛或不是有效 JSON 時回傳 `None`。
fn read_inside(root: &Path, rel: &str) -> Option<Value> {
    let root = root.canonicalize().ok()?;
    let file = root.join(rel).canonicalize().ok()?;
    if !file.starts_with(&root) || !file.is_file() {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

/// 收集 `path` 下的 `.md` 檔（遞迴，不跟隨符號連結，須在外掛 `root` 內）；`path` 為檔案時只收它。
fn collect_md(root: &Path, path: &Path, out: &mut BTreeSet<PathBuf>) {
    let (Ok(root), Ok(path)) = (root.canonicalize(), path.canonicalize()) else { return };
    if !path.starts_with(&root) {
        return;
    }
    if path.is_dir() {
        let Ok(read) = std::fs::read_dir(&path) else { return };
        for entry in read.filter_map(Result::ok).map(|e| e.path()).filter(|p| !p.is_symlink()) {
            collect_md(&root, &entry, out);
        }
    } else if path.is_file() && path.extension().is_some_and(|e| e == "md") {
        out.insert(path);
    }
}

/// `dir` 下的 `.md` 檔數（遞迴，不跟隨符號連結）。
fn count_md(dir: &Path) -> usize {
    let Ok(read) = std::fs::read_dir(dir) else { return 0 };
    read.filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| !p.is_symlink())
        .map(|p| {
            if p.is_dir() {
                count_md(&p)
            } else {
                usize::from(p.extension().is_some_and(|e| e == "md") && p.is_file())
            }
        })
        .sum()
}

#[cfg(test)]
mod tests;
