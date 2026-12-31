//! 外掛附的 hook（REQ-311 SA-348 批次 1b）：與設定檔 hook 共用同一套執行端（`run_handler`、`judge`、`merge`），
//! 這裡只保存外掛的來源、根目錄、資料目錄，以及讓解壓縮目錄存活的持有者。

use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::{HookArgs, HookCommand, HookMatcher};
use std::any::Any;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 一個已載入外掛的 hook。
#[derive(Clone)]
pub struct PluginHooks {
    /// 外掛名稱（原始值；顯示時一律經 `printable`）。
    pub name: String,
    /// 外掛根目錄（`CLAUDE_PLUGIN_ROOT`）。
    pub root: PathBuf,
    /// 外掛資料目錄（`CLAUDE_PLUGIN_DATA`）；沒有家目錄時為 `None`，執行前檢查失敗（見 [`precheck`]）。
    pub data_dir: Option<PathBuf>,
    /// 依來源順序的（事件名稱、matcher 群組）。
    pub groups: Vec<(String, HookMatcher)>,
    /// 解壓縮目錄等資源；所有複製共用，直到最後一個使用者結束才釋放。
    pub keep_alive: Arc<dyn Any + Send + Sync>,
}

impl std::fmt::Debug for PluginHooks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PluginHooks")
            .field("name", &self.name)
            .field("groups", &self.groups.len())
            .finish_non_exhaustive()
    }
}

/// 執行前檢查（失敗依 `onFailure` 處理，見 `failure.rs`）：
/// 外掛根目錄須存在（FR-311-25）；`${user_config.` 不執行（FR-311-10）；
/// 資料目錄不可得（沒有家目錄）時不執行，避免把關 hook 無聲失效；command hook 第一次執行時建立資料目錄（0700）。
pub(crate) fn precheck(hook: &HookCommand, plugin: &PluginHooks) -> Result<(), String> {
    if !plugin.root.is_dir() {
        return Err(format!("Plugin directory does not exist: {}", printable(&plugin.root.display().to_string())));
    }
    let args: &[String] = match &hook.args {
        HookArgs::List(args) => args,
        _ => &[],
    };
    if std::iter::once(hook.command.as_str()).chain(args.iter().map(String::as_str)).any(|s| s.contains("${user_config.")) {
        return Err(
            "hook uses ${user_config.*}, which ommd does not support for plugins yet; the hook was not run".to_string(),
        );
    }
    // HTTP hook 不使用資料目錄，不因沒有家目錄而失敗。
    if hook.kind == "command" {
        let Some(data_dir) = plugin.data_dir.as_deref() else {
            return Err("home directory unknown, so the plugin data directory is unavailable; the hook was not run".to_string());
        };
        create_data_dir(data_dir).map_err(|e| {
            format!("cannot create plugin data directory {}: {e}", printable(&data_dir.display().to_string()))
        })?;
    }
    Ok(())
}

/// 建立資料目錄（已存在則不動，包括符號連結）；Unix 權限 0700。
pub fn create_data_dir(dir: &Path) -> std::io::Result<()> {
    if std::fs::symlink_metadata(dir).is_ok() {
        return Ok(());
    }
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)
}
