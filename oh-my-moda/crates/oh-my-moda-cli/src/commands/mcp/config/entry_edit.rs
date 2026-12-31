//! D-079：MCP 設定檔的唯一寫入介面：「新增指定條目」、「移除指定條目」，以及供
//! `session_load::user_choices` 記錄核准選擇的「修改 `~/.ommd.json` 的單一專案」（D-137）。
//!
//! 直接在原始 JSON 上只動那一條；其他條目（含 ommd 不認得的欄位）與檔內其他鍵原樣保留。
//! 設定檔與 Claude Code 共用，不得提供「以整個 map 覆寫 `mcpServers`」的函式。
//! 檔案不是合法 JSON、或路徑上任一層不是物件時回錯誤，檔案不變。
//! 從讀取到寫回都持有 `file_update::lock`，同時執行的 ommd（含 `ommd purge`）不會蓋掉彼此的更新（SA-344）。

use super::entry_format::StoredEntry;
use super::{config_path_for_scope, local_store, old_user_config_path, McpServerConfig, Scope};
use anyhow::{bail, Context, Result};
use oh_my_moda_config::file_update::{self, in_place};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

const SERVERS: &str = "mcpServers";
/// 只有使用者本人可讀寫（設定可能含 env、header 等敏感值）。
const PRIVATE: u32 = 0o600;

/// 一個設定檔中 `mcpServers` 的位置與權限規則。
struct Target {
    path: PathBuf,
    /// 根節點到 `mcpServers` 的鍵。
    keys: Vec<String>,
    /// 一律使用的權限；None＝沿用原檔。
    forced_mode: Option<u32>,
    /// 新建檔案的權限；None＝一般權限（依 umask）。
    new_mode: Option<u32>,
}

impl Target {
    fn for_scope(scope: Scope, cwd: &Path) -> Self {
        let path = config_path_for_scope(scope, cwd);
        let servers = SERVERS.to_string();
        match scope {
            Scope::Local => Self {
                path,
                keys: vec!["projects".to_string(), local_store::project_key(cwd), servers],
                forced_mode: Some(PRIVATE),
                new_mode: None,
            },
            // 會進版控，新建時不設為 0600。
            Scope::Project => Self { path, keys: vec![servers], forced_mode: None, new_mode: None },
            Scope::User => Self::user_file(path),
        }
    }

    fn user_file(path: PathBuf) -> Self {
        Self { path, keys: vec![SERVERS.to_string()], forced_mode: None, new_mode: Some(PRIVATE) }
    }
}

/// 新增條目（一次寫檔）；任一名稱已存在則回錯誤、不寫入。`new` 為空時不動作。
pub(crate) fn add_entries(
    scope: Scope,
    cwd: &Path,
    new: &BTreeMap<String, McpServerConfig>,
) -> Result<()> {
    if new.is_empty() {
        return Ok(());
    }
    let target = Target::for_scope(scope, cwd);
    let _lock = file_update::lock(&target.path)?;
    let mut root = read_root(&target.path)?.unwrap_or_default();
    let servers = object_at(&mut root, &target.keys, &target.path)?;
    for (name, cfg) in new {
        if servers.contains_key(name) {
            bail!("MCP server '{}' 已存在於 {}", name, target.path.display());
        }
        servers.insert(name.clone(), serde_json::to_value(StoredEntry::from(cfg))?);
    }
    write_root(&target, root)
}

/// 修改狀態檔 `state`（`~/.ommd.json`）的 `projects.<cwd>` 物件，必要時建立；其他內容原樣保留。
pub(in crate::commands::mcp) fn edit_state_project(
    state: &Path,
    cwd: &Path,
    edit: impl FnOnce(&mut Map<String, Value>),
) -> Result<()> {
    let target = Target {
        path: state.to_path_buf(),
        keys: vec!["projects".to_string(), local_store::project_key(cwd)],
        forced_mode: Some(PRIVATE),
        new_mode: None,
    };
    let _lock = file_update::lock(&target.path)?;
    let mut root = read_root(&target.path)?.unwrap_or_default();
    edit(object_at(&mut root, &target.keys, &target.path)?);
    write_root(&target, root)
}

/// 移除條目；回傳是否存在。不存在時不寫檔，也不建立檔案。
pub(crate) fn remove_entry(scope: Scope, cwd: &Path, name: &str) -> Result<bool> {
    remove_from(&Target::for_scope(scope, cwd), name)
}

/// 移除 user scope 舊檔（~/.claude/mcp.json）的條目；回傳是否存在。
pub(crate) fn remove_old_user_entry(name: &str) -> Result<bool> {
    remove_from(&Target::user_file(old_user_config_path()), name)
}

fn remove_from(target: &Target, name: &str) -> Result<bool> {
    let _lock = file_update::lock(&target.path)?;
    let Some(mut root) = read_root(&target.path)? else {
        return Ok(false);
    };
    let mut servers = &mut root;
    for key in &target.keys {
        let Some(child) = servers.get_mut(key) else {
            return Ok(false);
        };
        servers = as_object(child, key, &target.path)?;
    }
    if servers.remove(name).is_none() {
        return Ok(false);
    }
    write_root(target, root)?;
    Ok(true)
}

/// 讀取根物件；檔案不存在回傳 None。
fn read_root(path: &Path) -> Result<Option<Map<String, Value>>> {
    let content = match oh_my_moda_config::link_registry::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("failed to read {}", path.display())),
    };
    let value: Value = serde_json::from_str(&content)
        .with_context(|| format!("invalid JSON: {}", path.display()))?;
    match value {
        Value::Object(root) => Ok(Some(root)),
        _ => bail!("{} 的根節點必須是 JSON 物件，拒絕覆寫", path.display()),
    }
}

/// 依 `keys` 逐層取得（必要時建立）子物件；既有值不是物件時報錯。
fn object_at<'a>(
    root: &'a mut Map<String, Value>,
    keys: &[String],
    path: &Path,
) -> Result<&'a mut Map<String, Value>> {
    let mut object = root;
    for key in keys {
        let child = object.entry(key.clone()).or_insert_with(|| Value::Object(Map::new()));
        object = as_object(child, key, path)?;
    }
    Ok(object)
}

fn as_object<'a>(value: &'a mut Value, key: &str, path: &Path) -> Result<&'a mut Map<String, Value>> {
    match value.as_object_mut() {
        Some(object) => Ok(object),
        None => bail!("{} 的 '{}' 不是 JSON 物件，拒絕覆寫", path.display(), key),
    }
}

/// 既有檔案原地寫入，不存在時以同目錄暫存檔＋rename 建立；路徑是 symlink 時寫到目標檔，symlink 保留。
fn write_root(target: &Target, root: Map<String, Value>) -> Result<()> {
    let content = serde_json::to_string_pretty(&Value::Object(root))?;
    let path = resolve_symlink(&target.path)?;
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir).with_context(|| format!("failed to create dir {}", dir.display()))?;
    let mode = target.forced_mode.or_else(|| existing_mode(&path)).or(target.new_mode);
    if in_place::overwrite(&path, content.as_bytes(), mode.and_then(in_place::mode))
        .with_context(|| format!("failed to write {}", path.display()))?
    {
        return Ok(());
    }
    let file_name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = dir.join(format!("{file_name}.tmp-{}", std::process::id()));
    let result = write_new_file(&tmp, &content, mode)
        .with_context(|| format!("failed to write {}", tmp.display()))
        .and_then(|()| {
            fs::rename(&tmp, &path)
                .with_context(|| format!("failed to rename {} to {}", tmp.display(), path.display()))
        });
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// 逐層解析檔案本身的 symlink；目標尚未建立時也回傳目標路徑（`canonicalize` 會失敗）。
fn resolve_symlink(path: &Path) -> Result<PathBuf> {
    const MAX_LINKS: usize = 40;
    let mut current = path.to_path_buf();
    for _ in 0..MAX_LINKS {
        let Ok(link) = fs::read_link(&current) else {
            return Ok(current);
        };
        current = current.parent().unwrap_or_else(|| Path::new(".")).join(link);
    }
    bail!("{} 的 symlink 層數過多", path.display())
}

fn existing_mode(path: &Path) -> Option<u32> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).ok().map(|m| m.permissions().mode() & 0o7777)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        None
    }
}

/// 建立暫存檔並寫入；`mode` 為 None 時用一般權限。
fn write_new_file(path: &Path, content: &str, mode: Option<u32>) -> std::io::Result<()> {
    // 先前中斷留下的同名暫存檔；以 create_new 建立，不跟隨既有的 symlink。
    let _ = fs::remove_file(path);
    let mut options = fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    if mode.is_some() {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(PRIVATE);
    }
    let mut file = options.open(path)?;
    #[cfg(unix)]
    if let Some(mode) = mode {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(mode))?;
    }
    #[cfg(not(unix))]
    let _ = mode;
    file.write_all(content.as_bytes())?;
    file.sync_all()
}
