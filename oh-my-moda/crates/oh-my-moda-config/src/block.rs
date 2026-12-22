//! Working-directory fence: `permissions.blockReadsOutsideWorkingDirectories`
//! and `permissions.blockWritesOutsideWorkingDirectories` (REQ-172).
//!
//! Pure helpers. The block booleans are loaded once from all settings layers
//! (any-true-wins; managed fail-closed) and cached. `block_decision` is a pure
//! path comparison with canonicalize + fail-closed: zero model requests, zero
//! network, zero file writes at decision time (FR-172-16).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::Value;

use crate::permission::{normalize_path, path_within};

/// 兩個 block 鍵的有效狀態（any-true-wins：任一層 true 即生效，FR-172-02）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockConfig {
    pub block_reads: bool,
    pub block_writes: bool,
    /// managed 權限物件不可解析 → fail-closed 開啟兩者（FR-172-11）。
    pub managed_fail_closed: bool,
}

fn load_env(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.is_empty())
}

/// managed settings 路徑：`$OMMD_MANAGED_SETTINGS_FILE`（舊名 `OMD_MANAGED_SETTINGS_FILE`
/// 後備），否則 `/etc/oh-my-moda/managed-settings.json`（存在時）。
fn managed_settings_path() -> Option<PathBuf> {
    for key in ["OMMD_MANAGED_SETTINGS_FILE", "OMD_MANAGED_SETTINGS_FILE"] {
        if let Some(p) = load_env(key) {
            return Some(PathBuf::from(p));
        }
    }
    let p = PathBuf::from("/etc/oh-my-moda/managed-settings.json");
    p.exists().then_some(p)
}

/// 使用者／專案層設定檔候選（layer 標籤，與 `settings::candidate_settings_paths` 對齊）。
/// `"project"`（repo 層）的 additionalDirectories 不匯入 working directories（FR-172-05 / OQ-2）。
fn settings_layer_paths() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    if let Some(f) = load_env("OMMD_SETTINGS_FILE").or_else(|| load_env("OMD_SETTINGS_FILE")) {
        out.push(("custom".to_string(), PathBuf::from(f)));
    }
    if std::env::var("OMMD_SETTING_SOURCES").is_ok() {
        // 當使用者限定來源時，此模組仍以預設全部來源掃描 block 鍵（any-true-wins），
        // 不因設定來源過濾而漏掸任一層的 block 啟用。
    }
    for f in ["ommd.json", "ommd.yaml", "ommd.yml", ".claude/settings.json", ".claude/settings.yaml", ".claude/settings.yml"] {
        out.push(("project".to_string(), PathBuf::from(f)));
    }
    if let Some(home) = dirs::home_dir() {
        for f in ["settings.json", "settings.yaml", "settings.yml"] {
            out.push(("user".to_string(), home.join(".ommd").join(f)));
            out.push(("user".to_string(), home.join(".claude").join(f)));
        }
    }
    out
}

/// 所有設定檔層（含 managed）。`project` 即 repo 層。
fn all_setting_layers() -> Vec<(String, PathBuf)> {
    let mut out = settings_layer_paths();
    if let Some(p) = managed_settings_path() {
        out.push(("managed".to_string(), p));
    }
    out
}

/// 解析單一 settings 檔的兩個 block 布林鍵。
/// 傳回 `Err(())` 代表檔案無法讀取/解析（呼叫端自行判斷 fail-closed）；
/// 鍵缺失或非布林回傳 `false`（非布林忽略並警告，不 fail-open，FR-172-01）。
fn permissions_block_bools(path: &Path) -> Result<(bool, bool), ()> {
    let content = std::fs::read_to_string(path).map_err(|_| ())?;
    let value: Value = serde_json::from_str(&content).map_err(|_| ())?;
    let Value::Object(obj) = value else { return Ok((false, false)) };
    let permissions = match obj.get("permissions") {
        Some(Value::Object(p)) => p,
        _ => return Ok((false, false)),
    };
    let mut reads = false;
    let mut writes = false;
    for (key, target) in [
        ("blockReadsOutsideWorkingDirectories", &mut reads),
        ("blockWritesOutsideWorkingDirectories", &mut writes),
    ] {
        match permissions.get(key) {
            None => {}
            Some(Value::Bool(b)) => *target = *b,
            Some(_) => {
                eprintln!("warning: permissions.{key} 型別非布林，已忽略（視為未設定；不 fail-open）");
            }
        }
    }
    Ok((reads, writes))
}

/// 載入所有層的 block 狀態（any-true-wins），managed 不可解析則 fail-closed（FR-172-11）。
fn load_block_config() -> BlockConfig {
    let mut config = BlockConfig::default();
    let mut stopped = false;

    for (layer, path) in all_setting_layers() {
        if !path.exists() {
            continue;
        }
        match permissions_block_bools(&path) {
            Ok((reads, writes)) => {
                config.block_reads |= reads;
                config.block_writes |= writes;
            }
            Err(()) => {
                // 語法損毀：不得 fall-through 放行（FR-172-01 紅線）。managed
                // 層損毀 → fail-closed；file 層損毀亦視為開啟並停止掃描後續層。
                config.block_reads = true;
                config.block_writes = true;
                if layer == "managed" {
                    config.managed_fail_closed = true;
                }
                eprintln!("warning: settings 檔 {}（{layer}）無法解析，blockReads/blockWrites 已 fail-closed 開啟", path.display());
                stopped = true;
                break;
            }
        }
    }
    if stopped {
        eprintln!("warning: permissions.blockReadsOutsideWorkingDirectories / blockWritesOutsideWorkingDirectories 已因 settings 解析失敗而啟用（fail-closed）");
    }
    config
}

static BLOCK_CONFIG: OnceLock<BlockConfig> = OnceLock::new();

fn block_config() -> BlockConfig {
    *BLOCK_CONFIG.get_or_init(load_block_config)
}

/// working directories 之外的額外目錄：user / managed / custom 層的
/// `permissions.additionalDirectories`（CC 格式；repo / project 層不匯入，FR-172-05 / OQ-2）。
/// 僅讀 `permissions.additionalDirectories`，不再讀設定檔頂層 `additionalDirectories`
///（D-066 缺陷：CC 格式鍵不生效，頂層鍵反而生效）。
/// `layers` 可供測試傳入控管的設定檔路徑；生產端由 `extra_working_dirs()` 傳入所有層。
pub(crate) fn collect_extra_dirs(layers: &[(String, PathBuf)]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for (layer, path) in layers {
        if !path.exists() || layer == "project" {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(path) else { continue };
        let Ok(value) = serde_json::from_str::<Value>(&content) else { continue };
        let Value::Object(obj) = value else { continue };
        let permissions = match obj.get("permissions") {
            Some(Value::Object(p)) => p,
            _ => continue,
        };
        let Value::Array(arr) = permissions
            .get("additionalDirectories")
            .cloned()
            .unwrap_or(Value::Array(vec![]))
        else {
            continue;
        };
        for entry in arr {
            let Value::String(s) = entry else { continue };
            out.push(PathBuf::from(s));
        }
    }
    out
}

fn extra_working_dirs() -> Vec<PathBuf> {
    collect_extra_dirs(&all_setting_layers())
}

static BLOCK_EXTRA_DIRS: OnceLock<Vec<PathBuf>> = OnceLock::new();

pub(crate) fn block_extra_dirs() -> Vec<PathBuf> {
    BLOCK_EXTRA_DIRS.get_or_init(extra_working_dirs).clone()
}

/// working directories = canonicalize(cwd) ∪ user/managed/custom `permissions.additionalDirectories` ∪ `--add-dir`。
pub(crate) fn working_directories(cwd: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let cwd_abs = if cwd.is_absolute() {
        cwd.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    };
    if let Ok(canon) = cwd_abs.canonicalize() {
        dirs.push(canon);
    } else {
        dirs.push(cwd_abs.clone());
    }
    for extra in block_extra_dirs() {
        let abs = if extra.is_absolute() {
            extra.clone()
        } else {
            cwd_abs.join(&extra)
        };
        let canon = abs.canonicalize().unwrap_or(abs);
        if !dirs.iter().any(|d| d == &canon) {
            dirs.push(canon);
        }
    }
    // SA-015：`--add-dir`（註冊時已 canonicalize 並排除無效目錄）。
    for dir in crate::add_dir::cli_dirs() {
        if !dirs.contains(dir) {
            dirs.push(dir.clone());
        }
    }
    dirs
}

/// 受 blockWrites 自我保護的 settings 檔（FR-172-06）。
fn settings_files(cwd: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let cwd_base = if cwd.is_absolute() {
        cwd.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    };
    let cwd_base = cwd_base.canonicalize().unwrap_or(cwd_base);
    for f in [
        ".claude/settings.json",
        ".claude/settings.local.json",
        "ommd.json",
        "ommd.yaml",
        "ommd.yml",
        ".claude/settings.yaml",
        ".claude/settings.yml",
    ] {
        out.push(cwd_base.join(f));
    }
    if let Some(f) = load_env("OMMD_SETTINGS_FILE").or_else(|| load_env("OMD_SETTINGS_FILE")) {
        out.push(PathBuf::from(f));
    }
    if let Some(home) = home {
        out.push(home.join(".claude").join("settings.json"));
    }
    if let Some(p) = managed_settings_path() {
        out.push(p);
    }
    out
}

/// 解析目標路徑為盡可能正規化的絕對路徑（canonicalize，解析 symlink 與 `..`）。
/// 無法正規化時回傳 `None`（caller 應 fail-closed 拒絕，FR-172-14）。
fn resolve_target(path: &Path, cwd: &Path) -> Option<PathBuf> {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    if abs.exists() {
        return abs.canonicalize().ok();
    }
    if let Some(parent) = abs.parent() {
        if parent.exists() {
            let pc = parent.canonicalize().ok()?;
            return Some(pc.join(abs.file_name()?));
        }
    }
    None
}

/// 路徑是否位於任一 working directory 內（元件邊界，`/work/proj2` 不屬於 `/work/proj`）。
fn within_working_dirs(resolved: &Path, dirs: &[PathBuf]) -> bool {
    dirs.iter().any(|d| path_within(resolved, d))
}

/// fail-closed 拒絕訊息（無法正規化目標路徑，FR-172-14）。
fn fail_closed_deny(key: &str, target: &Path) -> String {
    format!(
        "permission denied by settings: {key} cannot resolve path '{}' (fail-closed: unable to canonicalize); refusing access",
        target.display()
    )
}

/// 回傳 `Some(拒絕訊息)` 表示該檔案工具呼叫被 block 拒絕；`None` 表示不由 block 拒絕。
/// 訊息單行，含設定鍵名、被拒路徑與解除方式（FR-172-07），不含憑證。
pub fn block_decision(
    tool_name: &str,
    tool_args: &Value,
    cwd: &Path,
    home: Option<&Path>,
    memory_dir: Option<&Path>,
) -> Option<String> {
    block_decision_with_config(block_config(), tool_name, tool_args, cwd, home, memory_dir)
}

/// 同上，但採用呼叫者提供的 `BlockConfig`（供測試直接控制兩個 block 鍵）。
fn block_decision_with_config(
    config: BlockConfig,
    tool_name: &str,
    tool_args: &Value,
    cwd: &Path,
    home: Option<&Path>,
    memory_dir: Option<&Path>,
) -> Option<String> {
    let dirs = working_directories(cwd);

    // blockReads：read / grep / glob / memory（FR-172-03；OQ-8 納入 memory 讀取）。
    // glob 的 pattern 可能含萬用字元無法 canonicalize，改用 lexical normalize；
    // read/grep/memory 為具體路徑，使用 canonicalize（fail-closed，FR-172-14）。
    if config.block_reads && matches!(tool_name, "read" | "grep" | "glob" | "memory") {
        let target: Option<PathBuf> = match tool_name {
            "memory" => memory_dir.map(|d| d.to_path_buf()),
            "glob" => tool_args
                .get("pattern")
                .and_then(Value::as_str)
                .map(|s| normalize_path(s, cwd, home)),
            _ => tool_args
                .get("path")
                .and_then(Value::as_str)
                .map(|s| PathBuf::from(s)),
        };
        let Some(target) = target else { return None };
        let resolved = if tool_name == "glob" {
            // glob pattern 已 lexical normalize；不存在也視為可比對（不 fail-closed）。
            target.clone()
        } else {
            match resolve_target(&target, cwd) {
                Some(resolved) => resolved,
                None => return Some(fail_closed_deny("permissions.blockReadsOutsideWorkingDirectories", &target)),
            }
        };
        if !within_working_dirs(&resolved, &dirs) {
            return Some(format!(
                "permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '{}' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow",
                target.display()
            ));
        }
    }

    // blockWrites：write / edit（FR-172-04；settings 檔自我保護 FR-172-06 優先）。
    if config.block_writes && matches!(tool_name, "write" | "edit") {
        let path = tool_args.get("path").and_then(Value::as_str)?;
        let target = PathBuf::from(path);
        let resolved = match resolve_target(&target, cwd) {
            Some(resolved) => resolved,
            None => return Some(fail_closed_deny("permissions.blockWritesOutsideWorkingDirectories", &target)),
        };
        if settings_files(cwd, home).iter().any(|sf| {
            *sf == resolved || sf.canonicalize().map_or(false, |c| c == resolved)
        }) {
            return Some(format!(
                "permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write to settings file '{}'; settings files always protected when blockWrites is on",
                target.display()
            ));
        }
        if !within_working_dirs(&resolved, &dirs) {
            return Some(format!(
                "permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '{}' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow",
                target.display()
            ));
        }
    }
    None
}

#[cfg(test)]
mod tests;
