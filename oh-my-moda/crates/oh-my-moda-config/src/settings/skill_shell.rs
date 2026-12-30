//! `disableSkillShellExecution`（SA-331；REQ-302 FR-302-07）：不執行技能與自訂命令中的內嵌命令。

use super::hook_types;
use serde_json::{Map, Value};
use std::path::Path;

const KEY: &str = "disableSkillShellExecution";

/// 單一設定檔的值；`Err` 為不合法值的型別描述，不含內容。
pub type Switch = Option<Result<bool, &'static str>>;

pub(super) fn parse(obj: &Map<String, Value>) -> Switch {
    obj.get(KEY).map(|v| v.as_bool().ok_or_else(|| hook_types::describe(v)))
}

/// 依序判定：managed 為 `true` → 停用；`--settings`、local 有設定 → 以它為準；使用者層或專案層任一為
/// `true` → 停用。專案層不能取消使用者的設定。不合法的值在 managed 層視為 `true`，其他層忽略，都會警告。
///
/// `layers` 為（層, 路徑, 值），非 managed 的部分低→高。
pub(super) fn disabled(layers: &[(&str, &Path, Switch)], warnings: &mut Vec<String>) -> bool {
    let (mut managed, mut chosen, mut lower) = (false, None, false);
    for (layer, path, value) in layers {
        let is_managed = *layer == "managed";
        if let Some(Err(got)) = value {
            let effect = if is_managed { "視為 true" } else { "忽略這個設定" };
            warnings.push(format!("{}：{KEY} 必須是 true 或 false（得到 {got}），{effect}", path.display()));
        }
        let valid = value.and_then(Result::ok);
        match *layer {
            "managed" => managed = value.is_some_and(|v| v.unwrap_or(true)),
            "local" | "custom" => chosen = valid.or(chosen),
            _ => lower |= valid == Some(true),
        }
    }
    managed || chosen.unwrap_or(lower)
}

#[cfg(test)]
mod tests;
