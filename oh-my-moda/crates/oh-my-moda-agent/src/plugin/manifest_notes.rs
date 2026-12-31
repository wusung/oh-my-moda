//! `plugin.json` 中格式錯誤、載入時被忽略的說明性欄位（REQ-139）。

use super::manifest::field_error;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// 壞掉時外掛照常載入的欄位，依字母序。
const IGNORABLE: &[&str] =
    &["$schema", "author", "description", "displayName", "homepage", "keywords", "license", "repository", "version"];

/// 一個被忽略的欄位。`reason` 以欄位名稱開頭，不含欄位的值。
#[derive(Debug, PartialEq, Eq)]
pub struct IgnoredField {
    pub file: PathBuf,
    pub reason: String,
}

/// 找出外掛目錄 `root` 中被忽略的欄位。讀不到或不是合法 JSON 的檔案略過（由 `plugin validate` 回報）。
pub fn ignored_fields(root: &Path) -> Vec<IgnoredField> {
    super::layout::MANIFEST_FILES
        .iter()
        .map(|file| root.join(file))
        .filter_map(|file| {
            let manifest: Value = serde_json::from_str(&std::fs::read_to_string(&file).ok()?).ok()?;
            Some((file, manifest))
        })
        .flat_map(|(file, manifest)| {
            IGNORABLE
                .iter()
                .filter_map(|field| field_error(field, manifest.get(field)?))
                .map(|reason| IgnoredField { file: file.clone(), reason })
                .collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod tests;
