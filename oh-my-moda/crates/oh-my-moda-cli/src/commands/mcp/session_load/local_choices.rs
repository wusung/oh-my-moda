//! D-086：專案 `.mcp.json` 伺服器的核准選擇存在 `<cwd>/.claude/settings.local.json`
//! 的 `enabledMcpjsonServers`／`disabledMcpjsonServers`（對齊 Claude Code），
//! 不再寫進會進版控的 `.mcp.json`。
//!
//! 寫入只改這兩個鍵、保留檔內其他所有鍵；以同目錄暫存檔＋rename 寫回，檔案不存在就建立。
//! 檔案存在但不是 JSON 物件時回錯誤，不覆寫。

use anyhow::{bail, Context, Result};
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

const ENABLED: &str = "enabledMcpjsonServers";
const DISABLED: &str = "disabledMcpjsonServers";

/// `<cwd>/.claude/settings.local.json`。
pub(crate) fn settings_local_path(cwd: &Path) -> PathBuf {
    cwd.join(".claude").join("settings.local.json")
}

/// 記錄選擇：`enabled` 加進 `enabledMcpjsonServers`、`disabled` 加進 `disabledMcpjsonServers`；
/// 同名者從另一個清單移除。
pub(crate) fn record(cwd: &Path, enabled: &[String], disabled: &[String]) -> Result<()> {
    if enabled.is_empty() && disabled.is_empty() {
        return Ok(());
    }
    update(&settings_local_path(cwd), |map| {
        add_names(map, ENABLED, enabled);
        remove_names(map, DISABLED, enabled);
        add_names(map, DISABLED, disabled);
        remove_names(map, ENABLED, disabled);
    })
}

/// 從兩個清單移除 `names`（`reset-project-choices`）；回傳移除的項目數。檔案不存在時不建立。
pub(crate) fn clear(cwd: &Path, names: &[String]) -> Result<usize> {
    let path = settings_local_path(cwd);
    if !path.exists() {
        return Ok(0);
    }
    let mut removed = 0;
    update(&path, |map| {
        removed = remove_names(map, ENABLED, names) + remove_names(map, DISABLED, names);
    })?;
    Ok(removed)
}

fn add_names(map: &mut Map<String, Value>, key: &str, names: &[String]) {
    if names.is_empty() {
        return;
    }
    let entry = map.entry(key.to_string()).or_insert_with(|| Value::Array(Vec::new()));
    if !entry.is_array() {
        *entry = Value::Array(Vec::new());
    }
    let list = entry.as_array_mut().expect("剛確認為陣列");
    for name in names {
        if !list.iter().any(|v| v.as_str() == Some(name)) {
            list.push(Value::String(name.clone()));
        }
    }
}

fn remove_names(map: &mut Map<String, Value>, key: &str, names: &[String]) -> usize {
    let Some(list) = map.get_mut(key).and_then(Value::as_array_mut) else {
        return 0;
    };
    let before = list.len();
    list.retain(|v| !v.as_str().is_some_and(|s| names.iter().any(|n| n == s)));
    before - list.len()
}

/// 讀入（不存在或空白＝空物件）、套用 `edit`、以暫存檔＋rename 寫回。
fn update(path: &Path, edit: impl FnOnce(&mut Map<String, Value>)) -> Result<()> {
    let mut map = match fs::read_to_string(path) {
        Ok(text) if text.trim().is_empty() => Map::new(),
        Ok(text) => match serde_json::from_str::<Value>(&text)
            .with_context(|| format!("invalid JSON: {}", path.display()))?
        {
            Value::Object(map) => map,
            _ => bail!("{} 不是 JSON 物件，不覆寫", path.display()),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Map::new(),
        Err(e) => return Err(e).with_context(|| format!("failed to read {}", path.display())),
    };
    edit(&mut map);
    let dir = path.parent().context("settings.local.json 沒有上層目錄")?;
    fs::create_dir_all(dir).with_context(|| format!("failed to create dir {}", dir.display()))?;
    let content = serde_json::to_string_pretty(&Value::Object(map))? + "\n";
    let tmp = dir.join(format!("settings.local.json.tmp-{}", std::process::id()));
    let result = fs::write(&tmp, content)
        .with_context(|| format!("failed to write {}", tmp.display()))
        .and_then(|()| {
            fs::rename(&tmp, path)
                .with_context(|| format!("failed to rename {} to {}", tmp.display(), path.display()))
        });
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests;
