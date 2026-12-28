//! 設定檔「是否損毀」的唯一判定（D-179）：權限的整檔 fail-closed 與 MCP 政策共用。
//!
//! 損毀＝檔案存在，但無法讀取、語法錯誤或頂層不是物件（含 0 位元組）。
//! 檔案有效、只有某個區段解析失敗，不算損毀。

use super::layer_merge::read_obj;
use crate::denied_mcp::SettingsLayer;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// 單一設定檔的讀取結果。
#[derive(Debug)]
pub(crate) enum LayerFile {
    Absent,
    Broken(anyhow::Error),
    Object(Map<String, Value>),
}

/// managed 檔只有確定不存在才算不存在（見 `managed_path::is_absent`）；
/// 其他層沿用權限載入的 `Path::exists`。
pub(crate) fn read_layer_file(layer: &str, path: &Path) -> LayerFile {
    let actual = crate::link_registry::locate(path);
    let absent = if layer == "managed" { crate::managed_path::is_absent(&actual) } else { !actual.exists() };
    if absent {
        return LayerFile::Absent;
    }
    match read_obj(path) {
        Ok(obj) => LayerFile::Object(obj),
        Err(e) => LayerFile::Broken(e),
    }
}

/// 本次會載入的設定檔；路徑皆為絕對路徑。
#[derive(Debug, Default)]
pub(crate) struct PolicyFiles {
    pub(crate) layers: Vec<SettingsLayer>,
    pub(crate) broken: Vec<PathBuf>,
}

/// 讀取 managed 與本次選取的使用者、專案、local、custom 設定檔。
pub(crate) fn read_policy_files() -> PolicyFiles {
    let cwd = std::env::current_dir().unwrap_or_default();
    let mut paths = super::local_main::with_main_local(super::candidate_settings_paths(), &cwd);
    paths.extend(super::resolve_managed_settings());
    read_files(paths)
}

fn read_files(paths: Vec<(String, PathBuf)>) -> PolicyFiles {
    let mut out = PolicyFiles::default();
    for (layer, path) in paths {
        let file = match read_layer_file(&layer, &path) {
            LayerFile::Object(obj) if super::local_main::is_main_local(&layer, &path, &std::env::current_dir().unwrap_or_default()) => LayerFile::Object(super::local_main::reduce(obj)),
            file => file,
        };
        // 專案層候選路徑是相對路徑；訊息要顯示完整路徑
        let path = std::path::absolute(&path).unwrap_or(path);
        match file {
            LayerFile::Absent => {}
            LayerFile::Broken(_) => out.broken.push(path),
            LayerFile::Object(obj) => out.layers.push(SettingsLayer { layer, path, value: Value::Object(obj) }),
        }
    }
    out
}

#[cfg(test)]
mod tests;
