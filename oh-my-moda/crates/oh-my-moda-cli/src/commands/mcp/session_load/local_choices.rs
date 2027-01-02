//! 舊版（D-086）把專案 `.mcp.json` 伺服器的選擇存在 `<cwd>/.claude/settings.local.json`。
//! D-137 起改存 `~/.ommd.json`（`user_choices`）；本檔只供 `reset-project-choices` 清除舊紀錄。
//!
//! 只改 `enabledMcpjsonServers`／`disabledMcpjsonServers`、保留檔內其他所有鍵；既有檔案原地寫回。檔案存在但不是 JSON 物件時回錯誤，不覆寫。

use anyhow::{bail, Context, Result};
use oh_my_moda_config::file_update::in_place;
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub(super) const ENABLED: &str = "enabledMcpjsonServers";
pub(super) const DISABLED: &str = "disabledMcpjsonServers";

/// `<cwd>/.claude/settings.local.json`。
pub(crate) fn settings_local_path(cwd: &Path) -> PathBuf {
    cwd.join(".claude").join("settings.local.json")
}

/// 從兩個清單移除 `names`（`reset-project-choices`）；回傳移除的項目數。檔案不存在時不建立。
pub(crate) fn clear(cwd: &Path, names: &[String]) -> Result<usize> {
    let path = settings_local_path(cwd);
    if !path.exists() {
        return Ok(0);
    }
    reject_links(&path)?;
    let mut removed = 0;
    update(&path, |map| {
        removed = remove_names(map, ENABLED, names) + remove_names(map, DISABLED, names);
    })?;
    Ok(removed)
}

/// `.claude` 目錄與設定檔本身都不得是連結（比照 `local_rules`）：惡意 repo 不應能改寫專案外的檔案。
fn reject_links(path: &Path) -> Result<()> {
    for target in path.parent().into_iter().chain([path]) {
        if fs::symlink_metadata(target).is_ok_and(|m| m.file_type().is_symlink()) {
            bail!("{} 是符號連結，不寫入", target.display());
        }
    }
    Ok(())
}

pub(super) fn remove_names(map: &mut Map<String, Value>, key: &str, names: &[String]) -> usize {
    let Some(list) = map.get_mut(key).and_then(Value::as_array_mut) else {
        return 0;
    };
    let before = list.len();
    list.retain(|v| !v.as_str().is_some_and(|s| names.iter().any(|n| n == s)));
    before - list.len()
}

/// 讀入（不存在或空白＝空物件）、套用 `edit`、寫回；不存在時以暫存檔＋rename 建立。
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
    if in_place::overwrite(path, content.as_bytes(), None).with_context(|| format!("failed to write {}", path.display()))? {
        return Ok(());
    }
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
