//! 取路徑的旗標與 `OMMD_SETTINGS_FILE`、`OMMD_MANAGED_SETTINGS_FILE`（D-268、D-273）：以啟動目錄轉為絕對路徑，之後切換到 worktree 不受影響。
//!
//! 背景工作階段的 worker 與 `respawn` 帶著原本的參數在 worktree 內啟動，因此改用紀錄的啟動目錄。
//! 只接上目錄，不展開 `~`，也不解析連結。`--file` 是下載的目的地，仍存到會話的工作目錄。

use super::system_prompt_files;
use crate::commands::background::{trust, worktree};
use crate::setup::config_file;
use crate::{Args, Commands};
use oh_my_moda_config::{inline_settings, link_registry};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const SETTINGS_VARS: [&str; 2] = ["OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE"];
const MANAGED_VARS: [&str; 2] = ["OMMD_MANAGED_SETTINGS_FILE", "OMD_MANAGED_SETTINGS_FILE"];

/// `main` 在讀取任何設定、建立 worktree 與其他執行緒之前呼叫。指定的檔案無法使用時結束。
/// 回傳啟動時登記的專案設定檔連結 id，供呼叫端在行程結束時釋放。
pub(crate) fn apply(args: &mut Args) -> Option<String> {
    // REQ-050 FR-050-01：早於任何設定檔的讀取與 `env` 套用。
    args.restricted = oh_my_moda_config::restricted::init(args.restricted);
    // SAFETY: 由呼叫端保證此時只有單一執行緒。
    unsafe { trust::take_link() };
    oh_my_moda_agent::tool::sandbox::recover_links(); // D-226：載入任何設定之前
    let startup_id = oh_my_moda_agent::tool::sandbox::register_startup_settings(); // D-226：鎖定專案設定檔的連結目標
    let here = std::env::current_dir().unwrap_or_default();
    let base = worktree::launch_dir().unwrap_or_else(|| here.clone());
    let checked = check(args, &base, starts_session(args)).and_then(|()| system_prompt_files::load(args, &base));
    let settings = checked.and_then(|()| settings_file(args, &base)).unwrap_or_else(|e| {
        eprintln!("Error: {e}");
        std::process::exit(1);
    });
    for name in SETTINGS_VARS.into_iter().chain(MANAGED_VARS) {
        let relative = std::env::var_os(name).filter(|v| !v.is_empty() && Path::new(v).is_relative());
        if let Some(value) = relative {
            // SAFETY: 同上。
            unsafe { std::env::set_var(name, base.join(value)) };
        }
    }
    match settings {
        // SAFETY: 同上。
        Some(file) => unsafe { std::env::set_var(SETTINGS_VARS[0], file) },
        None => inline_settings::hold_inherited(),
    }
    let moves = args.worktree.is_some() || base != here;
    resolve(args, &base, moves);
    startup_id
}

/// `respawn` 在終止舊行程之前呼叫：紀錄的命令所需的檔案都還能使用。
pub(crate) fn check_recorded(args: &Args, base: &Path) -> Result<(), String> {
    if let Some(config) = &args.config {
        config_file::load(&base.join(config))?;
    }
    check(args, base, true)
}

/// 是否啟動會話。其他命令不受無法使用的 `OMMD_SETTINGS_FILE` 影響，才能用來建立該檔（D-273）。
fn starts_session(args: &Args) -> bool {
    match &args.command {
        None => !args.list_models && !args.device_code_flow && args.remote_control_client.is_none(),
        Some(Commands::AgentPrompt(a)) => !a.json,
        Some(Commands::ForwardSubagent { .. } | Commands::Ultrareview(_)) => true,
        Some(_) => false,
    }
}

/// 訊息使用使用者的寫法，文字與稍後實際載入時相同。
fn check(args: &Args, base: &Path, session: bool) -> Result<(), String> {
    match &args.settings {
        Some(value) => check_settings(value, base)?,
        None if session => check_variable(base)?,
        None => {}
    }
    system_prompt_files::check(args, base)?;
    // 其他情況由載入的程式回報；背景模式與 worktree 要在啟動行程、建立 worktree 之前知道。
    if !args.background && args.worktree.is_none() {
        return Ok(());
    }
    let missing = |path: &&str| path.is_empty() || !link_registry::exists(&base.join(path));
    if let Some(path) = args.mcp_config.as_deref().filter(missing) {
        return Err(format!("--mcp-config: --mcp-config file does not exist: {path}"));
    }
    if let Some(path) = args.plugin_dir.as_deref().filter(|path| !args.safe_mode && missing(path)) {
        return Err(format!("--plugin-dir: plugin path does not exist: {path}"));
    }
    Ok(())
}

/// 行內 JSON：以 `{` 開頭，語法錯誤時也不當成檔名。
pub(crate) fn inline(value: &Path) -> Option<&str> {
    value.to_str().map(str::trim).filter(|text| text.starts_with('{'))
}

/// 內容損壞的檔案由載入端 fail-closed，這裡只確認讀得到。
fn check_settings(value: &Path, base: &Path) -> Result<(), String> {
    if let Some(json) = inline(value) {
        let parsed = serde_json::from_str::<serde_json::Value>(json);
        // 只寫位置，不寫內容：可能含金鑰。
        return parsed.map(drop).map_err(|e| format!("--settings: invalid JSON at line {} column {}", e.line(), e.column()));
    }
    if value.to_string_lossy().contains(['{', '}', '"', '\n']) && !link_registry::exists(&base.join(value)) {
        return Err("--settings: the value is neither a readable file nor a JSON object starting with '{'".into());
    }
    check_file("--settings", value, base)
}

/// 環境變數指定的設定檔；空字串視同沒有設定，與載入時相同。
fn check_variable(base: &Path) -> Result<(), String> {
    let set = |name: &'static str| std::env::var_os(name).filter(|v| !v.is_empty()).map(|v| (name, v));
    let Some((name, value)) = SETTINGS_VARS.into_iter().find_map(set) else { return Ok(()) };
    if value.to_str().is_none() {
        return Err(format!("{name}: the path is not valid UTF-8")); // 載入時會當成沒有設定
    }
    if value.to_string_lossy().trim_start().starts_with('{') {
        return Err(format!("{name}: must be a file path; use --settings for inline JSON")); // 不印內容：可能含金鑰
    }
    check_file(name, Path::new(&value), base)
}

/// `label` 是旗標或環境變數的名稱。
fn check_file(label: &str, value: &Path, base: &Path) -> Result<(), String> {
    let (shown, full) = (value.display(), base.join(value));
    let opened = link_registry::canonicalize(&full).and_then(|file| {
        // 先看類型：開啟 FIFO 會一直等待。
        if file.metadata()?.is_file() { std::fs::File::open(file).map(|_| true) } else { Ok(false) }
    });
    match opened {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("{label}: not a regular file: '{shown}'")),
        // `<(…)` 是管線，解析不出路徑。
        Err(e) if e.kind() == ErrorKind::NotFound && std::fs::metadata(&full).is_ok_and(|m| !m.is_file()) => {
            Err(format!("{label}: not a regular file: '{shown}'"))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Err(format!("{label}: file not found: '{shown}'")),
        Err(e) => Err(format!("{label}: cannot read '{shown}': {e}")),
    }
}

/// `--settings` 實際載入的檔案；行內 JSON 存成這個會話專用的檔案。
fn settings_file(args: &Args, base: &Path) -> Result<Option<PathBuf>, String> {
    let Some(value) = &args.settings else { return Ok(None) };
    let Some(json) = inline(value) else { return Ok(Some(base.join(value))) };
    inline_settings::store(json).map(Some).map_err(|e| format!("--settings: cannot store the inline JSON: {e}"))
}

/// 沒有要換目錄（`moves`）而且檔案不存在時保留原樣，載入時的訊息才是使用者的寫法。
fn resolve(args: &mut Args, base: &Path, moves: bool) {
    let absolute = |path: &Path| {
        let full = base.join(path);
        let keep = path.as_os_str().is_empty() || !(moves || link_registry::exists(&full));
        if keep { path.to_path_buf() } else { full }
    };
    let settings = args.settings.as_mut().filter(|value| inline(value).is_none());
    let paths = [settings, args.config.as_mut(), args.debug_file.as_mut()];
    for path in paths.into_iter().flatten().chain(&mut args.add_dir) {
        *path = absolute(path);
    }
    let agents = args.agents.as_mut().filter(|_| args.agents_file); // 否則是行內 JSON
    // `--json-schema` 是 JSON；只有過渡期的檔案路徑寫法才要換成絕對路徑（SA-310）。
    let schema = args.json_schema.as_mut().filter(|value| serde_json::from_str::<serde_json::Value>(value).is_err() && base.join(value).is_file());
    for path in [args.mcp_config.as_mut(), args.plugin_dir.as_mut(), agents, schema].into_iter().flatten() {
        *path = absolute(Path::new(path.as_str())).to_string_lossy().into_owned();
    }
    if let Some(dir) = &mut args.paste_cache_dir {
        *dir = base.join(&*dir); // 用到時才建立
    }
}
