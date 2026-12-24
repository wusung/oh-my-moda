//! 合併各層設定檔的 `env`（REQ-297 FR-297-01、03、04、06）。
//!
//! 結果中的文字只有檔案與變數名稱，不含值（NFR-297-01）。

use super::blocked::is_blocked;
use crate::settings::layer_merge::read_obj;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(super) struct Entry {
    pub value: String,
    /// 提供這個值的設定檔。
    pub file: PathBuf,
}

/// 由高層至低層逐一加入；先加入者優先。
#[derive(Default)]
pub(super) struct Merged {
    pub entries: BTreeMap<String, Entry>,
    /// 給使用者看的警告：格式不能用的項目。
    pub warnings: Vec<String>,
    /// 給除錯記錄的說明：不能由設定檔設定的變數。
    pub blocked: Vec<String>,
}

impl Merged {
    /// `layers` 由高至低。只採用 managed、custom（`--settings`）與使用者層；專案層與 local 層
    /// 整段不生效（SA-320）。無法讀取的檔案由設定載入流程回報，這裡略過。
    pub fn from_files(layers: impl IntoIterator<Item = (String, PathBuf)>) -> Self {
        let mut merged = Self::default();
        merged.add_files(layers);
        merged
    }

    pub fn add_files(&mut self, layers: impl IntoIterator<Item = (String, PathBuf)>) {
        for (layer, file) in layers {
            if !matches!(layer.as_str(), "managed" | "custom" | "user") {
                continue;
            }
            if let Ok(settings) = read_obj(&file) {
                self.add(&layer, &file, &settings);
            }
        }
    }

    pub fn add(&mut self, layer: &str, file: &Path, settings: &Map<String, Value>) {
        let env = match settings.get("env") {
            None | Some(Value::Null) => return,
            Some(Value::Object(env)) => env,
            Some(_) => {
                self.warnings.push(format!("warning: {}：env 必須是物件，已略過整個區段", file.display()));
                return;
            }
        };
        for (name, value) in env {
            let value = match usable(name, value) {
                Ok(value) => value,
                Err(reason) => {
                    // `{:?}` 會跳脫控制字元
                    self.warnings.push(format!("warning: {}：已略過 env 的 {name:?}：{reason}", file.display()));
                    continue;
                }
            };
            if is_blocked(name, layer, &value) {
                self.blocked.push(format!("ignoring {name} in the env section of {}: it can't be set in settings files", file.display()));
                continue;
            }
            self.entries.entry(name.clone()).or_insert_with(|| Entry { value, file: file.to_path_buf() });
        }
    }
}

/// 可以放進行程環境的文字，或不能使用的原因。值不展開。
fn usable(name: &str, value: &Value) -> Result<String, &'static str> {
    if name.is_empty() || name.contains(['=', '\0']) {
        return Err("名稱不可為空，也不可含 = 或 NUL");
    }
    let value = match value {
        Value::String(text) => text.clone(),
        Value::Number(_) | Value::Bool(_) => value.to_string(),
        Value::Null | Value::Array(_) | Value::Object(_) => return Err("值必須是字串、數字或布林值"),
    };
    if value.contains('\0') { Err("值不可含 NUL") } else { Ok(value) }
}
