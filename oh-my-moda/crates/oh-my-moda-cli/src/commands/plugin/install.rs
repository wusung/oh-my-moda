use crate::*;
use oh_my_moda_agent::tool::bash::sandbox_status;
use super::state::{dir_name, save_registry, load_registry, InstalledPlugin, PluginRegistry};
use super::hook_notice;
use oh_my_moda_agent::plugin::mcp;
use oh_my_moda_agent::skills::SkillDefinition;
use oh_my_moda_config::printable::{printable, printable_json};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::io::AsyncReadExt;
use std::path::Path;
use std::time::Duration;

/// 外掛安裝命令的壁鐘逾時（秒）。
const INSTALL_COMMAND_TIMEOUT_SECS: u64 = 30;

/// `plugin install --json` 的單一外掛結果。
#[derive(Serialize)]
struct InstallJsonReport {
    plugin: String,
    source: String,
    version: String,
    #[serde(rename = "commandPrinted")]
    command_printed: bool,
    #[serde(rename = "commandFailed")]
    command_failed: bool,
    /// 事件 → hook 數（SA-348 裁決 10）。
    hooks: serde_json::Value,
    /// 外掛附的 MCP 伺服器：`[{"name","command"}]` 或 `[{"name","url"}]`。
    #[serde(rename = "mcpServers")]
    mcp_servers: Vec<Value>,
    /// 代理數量（取自外掛元件統計）。
    #[serde(rename = "agents")]
    agents: usize,
    /// 命令數量（取自外掛元件統計）。
    #[serde(rename = "commands")]
    commands: usize,
}

/// 已取得並驗證的外掛，以及 install 命令的結果。
struct Fetched {
    path: String,
    /// 清單的 `version`。
    version: Option<String>,
    command_printed: bool,
    /// 失敗或逾時的 install 命令。
    failed_commands: Vec<String>,
    /// 從 `.zip` 換入的版本；安裝紀錄寫入失敗時用來還原（D-276）。
    placed: Option<Placed>,
}

impl Fetched {
    /// 執行 `path` 的外掛宣告的 install 命令。
    async fn install(path: String, skills: &[SkillDefinition]) -> Self {
        let version = oh_my_moda_agent::plugin::version(Path::new(&path));
        let (command_printed, failed_commands) = run_each_install_command(skills).await;
        Self { path, version, command_printed, failed_commands, placed: None }
    }
}

fn build_agent(args: &Args) -> Agent {
    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref(), false);
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let model = model_access::moda_session(&*settings);
    let mut agent = Agent::new(model, settings.clone());
    agent.register_tool(BashTool::new().with_sandbox_status(sandbox_status(&settings)));
    agent.register_tool(ReadTool::new());
    agent.register_tool(WriteTool::new());
    agent.register_tool(EditTool::new());
    agent.register_tool(GlobTool::new());
    agent.register_tool(GrepTool::new());
    agent.register_tool(WebFetchTool::new());
    agent
}

pub(crate) async fn run(
    plugin: String,
    version: Option<String>,
    force: bool,
    json: bool,
    args: &Args,
    _mcp_config: &McpConfig,
) {
    let mut agent = build_agent(args);

    let plugin_path = std::path::Path::new(&plugin);
    // git 位址（REQ-125）以 repo 名稱為外掛名稱、位址為來源；其餘解析 plugin[@marketplace] 規格
    let git = resolve_git_source(&plugin, plugin_path.exists());
    let (name, source) = match &git {
        Some(g) => (g.repo.clone(), g.address.clone()),
        None => parse_plugin_spec(&plugin),
    };

    let display_name = display_name(plugin_path, &name);
    let plain = git.is_none() && !plugin_path.exists() && Archive::parse(&plugin).is_none();
    reject_bad_name(&display_name, plain);

    // 取得外掛之前先確認安裝紀錄可讀；損壞時停止，還沒有 clone、下載、搬檔或執行 install 命令（D-329）。
    if let Err(e) = load_registry() {
        registry_read_failed(None, e);
    }

    let fetched = fetch_plugin(&plugin, plugin_path, &git, json, &name, &source).await;
    // `--version` 優先，其次是清單的版本（D-266）。
    let version = version.or_else(|| fetched.as_ref()?.version.clone()).unwrap_or_default();
    // 沒有 install 命令時兩個結果都是 false。
    let (command_printed, failed_commands) = fetched.as_ref().map_or((false, Vec::new()), |f| (f.command_printed, f.failed_commands.clone()));
    let command_failed = !failed_commands.is_empty();
    let (installed_from, placed) = fetched.map_or((None, None), |f| (Some(f.path), f.placed));

    // 寫入前重讀：外掛的 install 命令可能改過安裝紀錄，不可沿用前面讀到的內容（D-329）。
    let mut reg = match load_registry() {
        Ok(reg) => reg,
        Err(e) => registry_read_failed(placed, e),
    };
    let entry = build_plugin_entry(
        display_name.clone(),
        version.clone(),
        source.clone(),
        installed_from.as_deref(),
    );
    persist_plugin_entry(&mut reg, entry, force, json, &name, placed);
    // 安裝已完成；命令失敗只說明，結束碼與 `--json` 欄位不變（D-276）。
    warn_failed_commands(&display_name, &failed_commands);

    let hooks = installed_from.as_deref().map(hook_notice::counts_at).unwrap_or_default();
    load_plugin_and_announce(&mut agent, &display_name, installed_from.as_deref(), &hooks, json);
    if !json {
        hook_notice::announce(&display_name, &hooks);
    }
    let (agents, commands, mcp_servers) = json_payload(Path::new(&plugin), installed_from.as_deref());
    emit_install_report(
        json,
        &display_name,
        &source,
        &version,
        command_printed,
        command_failed,
        &hooks,
        &mcp_servers,
        agents,
        commands,
    );
}

/// 取得外掛：git／archive／本機路徑，或純名稱向 marketplace 註冊。
async fn fetch_plugin(
    plugin: &str,
    plugin_path: &Path,
    git: &Option<git_source::GitSource>,
    json: bool,
    name: &str,
    source: &str,
) -> Option<Fetched> {
    if let Some(g) = git {
        return Some(git_install::install_from_git(g, json).await);
    }
    if let Some(archive) = Archive::parse(plugin) {
        return Some(archive.install(json).await);
    }
    if plugin_path.exists() {
        return Some(install_from_path(plugin, json).await);
    }
    // 純外掛名稱：先查已註冊的 marketplace，查無則報錯並以 rc=1 結束，不寫 registry。
    // name@marketplace 已明確指定來源，保留既定行為（直接註冊）。
    if !plugin.contains('@') && !is_plugin_in_marketplace(name) {
        let name = printable(name);
        eprintln!(
            "✘ Failed to install plugin \"{name}\": Plugin \"{name}\" not found in any configured marketplace."
        );
        std::process::exit(1);
    }
    if !json {
        println!("註冊外掛 '{}'（來源：{}）", printable(name), printable(source));
    }
    None
}

/// 載入外掛元件並告知 MCP 伺服器（--json 時不列印載入訊息）。
fn load_plugin_and_announce(
    agent: &mut Agent,
    display_name: &str,
    installed_from: Option<&str>,
    hooks: &hook_notice::Counts,
    json: bool,
) {
    if let Some(path) = installed_from {
        match agent.load_plugin_dir(path) {
            Ok(loaded) => {
                if !json {
                    println!("已載入 {loaded} 個元件至當前工作階段");
                }
            }
            Err(e) => eprintln!("Warning: 外掛已註冊但載入失敗：{}", printable(&e.to_string())),
        }
    }
    if let Some(path) = installed_from {
        crate::plugin_mcp::announce(&display_name, Path::new(path));
    }
}

/// 算出 `--json` 報告用的 agents/commands 數量與 MCP 伺服器列表。
fn json_payload(plugin: &Path, installed_from: Option<&str>) -> (usize, usize, Vec<Value>) {
    let counts = oh_my_moda_agent::plugin::component_counts(plugin);
    let agents = counts
        .iter()
        .find_map(|(k, n)| (k == &"agents").then_some(*n))
        .unwrap_or(0);
    let commands = counts
        .iter()
        .find_map(|(k, n)| (k == &"commands").then_some(*n))
        .unwrap_or(0);
    let mcp_servers = installed_from.map_or(Vec::new(), |path| plugin_mcp_servers(Path::new(path)));
    (agents, commands, mcp_servers)
}

/// 本地路徑安裝時，以目錄名稱為外掛名稱（較易於後續 enable/disable/uninstall 指稱）；其他用 `name`。
fn display_name(path: &Path, name: &str) -> String {
    if !path.is_dir() {
        return name.to_string();
    }
    dir_name(path).unwrap_or_else(|| name.to_string())
}

/// 名稱會用在路徑與指稱外掛：拒絕空字串、`.`、`..`，以結束碼 1 結束。
/// `plain`（純名稱或 `名稱@marketplace`）另外拒絕路徑分隔字元。
fn reject_bad_name(name: &str, plain: bool) {
    if matches!(name, "" | "." | "..") || (plain && name.contains(['/', '\\'])) {
        eprintln!("Error: PLG_INSTALL_NAME 外掛名稱不能使用：{}", printable(name));
        std::process::exit(1);
    }
}

/// 新會話自動載入用的安裝路徑：git、`.zip` 的安裝目錄或本機路徑，取絕對路徑（D-092）。
fn persistent_path(installed_from: Option<&str>) -> Option<String> {
    let path = Path::new(installed_from?);
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    Some(abs.to_string_lossy().into_owned())
}

/// 安裝紀錄讀取失敗：不寫檔，以結束碼 1 結束（D-329）。
fn registry_read_failed(placed: Option<Placed>, e: anyhow::Error) -> ! {
    stop(placed, &format!("Error: PLG_INSTALL_REGISTRY_READ 讀取外掛註冊失敗：{}", printable(&e.to_string())))
}

/// 印出錯誤、把 `placed` 還原成舊版，以結束碼 1 結束。
fn stop(placed: Option<Placed>, message: &str) -> ! {
    eprintln!("{message}");
    if let Some(Err(rollback)) = placed.map(Placed::roll_back) {
        eprintln!("{rollback}");
    }
    std::process::exit(1);
}

/// 將外掛條目寫入／更新註冊（冪等：同名外掛重複安裝會更新）；寫入失敗則離開程序。
/// `json` 為 true 時 stdout 必須保留純 JSON（--force 重新安裝訊息不印至 stdout）。
/// `placed` 在寫入成功後釋放（刪除舊版），寫入失敗時還原成舊版。
fn persist_plugin_entry(reg: &mut PluginRegistry, entry: InstalledPlugin, force: bool, json: bool, name: &str, placed: Option<Placed>) {
    if let Some(pos) = reg.plugins.iter().position(|p| p.name == entry.name) {
        reg.plugins[pos] = entry;
        if force && !json {
            println!("Force 重新安裝外掛：{}", printable(name));
        }
    } else {
        reg.plugins.push(entry);
    }
    if let Err(e) = save_registry(reg) {
        stop(placed, &format!("Error: PLG_INSTALL_REGISTRY_WRITE 寫入外掛註冊失敗：{e}"));
    }
}

/// 建立外掛註冊條目（冪等：同名外掛重複安裝會更新）。
fn build_plugin_entry(
    display_name: String,
    version: String,
    source: String,
    installed_from: Option<&str>,
) -> InstalledPlugin {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        .to_string();
    InstalledPlugin {
        name: display_name,
        version,
        enabled: true,
        source,
        installed_at: now,
        options: Default::default(),
        redirected_to: None,
        path: persistent_path(installed_from),
        hooks_notified: Some(true), // 安裝時已告知（SA-348 裁決 11）
        mcp_notified: Some(true),   // 安裝時已告知（REQ-333 OQ-1）
    }
}

/// 印出安裝結果：--json 時 stdout 僅含單一 JSON 物件（commandPrinted／commandFailed 兩布林欄位），
/// 非 --json 時印人類可讀訊息。
fn emit_install_report(
    json: bool,
    display_name: &str,
    source: &str,
    version: &str,
    command_printed: bool,
    command_failed: bool,
    hooks: &hook_notice::Counts,
    mcp_servers: &[Value],
    agents: usize,
    commands: usize,
) {
    if !json {
        println!("外掛 '{}' 已安裝並啟用", printable(display_name));
        return;
    }
    let report = InstallJsonReport {
        plugin: display_name.to_string(),
        source: source.to_string(),
        version: version.to_string(),
        command_printed,
        command_failed,
        hooks: hook_notice::json_value(hooks),
        mcp_servers: mcp_servers.to_vec(),
        agents,
        commands,
    };
    match printable_json(&report) {
        Ok(report_str) => println!("{report_str}"),
        Err(e) => {
            eprintln!("Error: PLG_INSTALL_JSON 序列化失敗：{e}");
            std::process::exit(1);
        }
    }
}

/// 驗證本地外掛目錄，並執行其宣告的 install 命令。
async fn install_from_path(plugin: &str, json: bool) -> Fetched {
    match oh_my_moda_agent::plugin::discover(Path::new(plugin)) {
        Ok((skills, _tempdir)) => {
            if !json {
                println!(
                    "✓ 已驗證本地外掛：{} ({} 個元件)",
                    printable(plugin),
                    skills.len()
                );
            }
            Fetched::install(plugin.to_string(), &skills).await
        }
        Err(e) => {
            eprintln!("Error: PLG_INSTALL_VALIDATE_PATH 驗證外掛失敗 {}：{}", printable(plugin), printable(&e.to_string()));
            std::process::exit(1);
        }
    }
}

/// 在 stderr 逐一列出失敗的 install 命令；`plugin install` 與 `plugin update` 共用。
pub(super) fn warn_failed_commands(name: &str, commands: &[String]) {
    for command in commands {
        eprintln!("Warning: 外掛 '{}' 的 install 命令執行失敗或逾時：{}", printable(name), printable(command));
    }
}

/// 依序執行所有 install 命令，失敗後仍繼續；回傳（是否有輸出, 失敗的命令）。
/// 非零結束碼、被訊號終止或逾時都算失敗。
async fn run_each_install_command(skills: &[SkillDefinition]) -> (bool, Vec<String>) {
    let mut command_printed = false;
    let mut failed_commands = Vec::new();
    for skill in skills {
        if let Some(command) = &skill.install {
            let (printed, failed) = run_install_command(command, Duration::from_secs(INSTALL_COMMAND_TIMEOUT_SECS)).await;
            command_printed = command_printed || printed;
            if failed {
                failed_commands.push(command.clone());
            }
        }
    }
    (command_printed, failed_commands)
}

/// 讀取外掛的 MCP 伺服器，以 `[{"name", "command"}]` 或 `[{"name", "url"}]` 傳回（`--json` 用）。
fn plugin_mcp_servers(path: &Path) -> Vec<Value> {
    let Ok(loaded) = mcp::load(path) else {
        return Vec::new();
    };
    loaded
        .servers
        .iter()
        .map(|s| {
            let mut obj = json!({});
            let map = obj.as_object_mut().unwrap();
            map.insert("name".to_string(), json!(s.key.clone()));
            if let Some(cmd) = &s.entry.command {
                map.insert("command".to_string(), json!(cmd));
            } else if let Some(url) = &s.entry.url {
                map.insert("url".to_string(), json!(url));
            }
            obj
        })
        .collect()
}

/// 執行單一外掛 install 命令。
///
/// 僅偵測 stderr 是否寫入至少一個位元組（commandPrinted），不緩存或轉寫
/// stderr 內容（NFR-121-03）；非零退出碼、訊號終止或逾時 kill 均視為
/// commandFailed（FR-121-03/04）。
async fn run_install_command(command: &str, timeout: Duration) -> (bool, bool) {
    let mut cmd = oh_my_moda_config::env::subprocess::sensitive_tokio_command("sh");
    let mut child = match cmd
        .arg("-c")
        .arg(command)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return (false, true),
    };

    let mut stderr = child.stderr.take().expect("stderr 已開啟 pipe");
    let mut buf = [0u8; 4096];
    let mut printed = false;

    let drained = tokio::time::timeout(timeout, async {
        loop {
            match stderr.read(&mut buf).await {
                Ok(0) => break,
                Ok(_) => {
                    printed = true;
                }
                Err(_) => break,
            }
        }
    })
    .await;

    let status = if drained.is_ok() {
        child.wait().await.ok()
    } else {
        let _ = child.kill().await;
        child.wait().await.ok()
    };

    let exit_failed = match status {
        Some(s) => !s.success(),
        None => true,
    };

    (printed, exit_failed || drained.is_err())
}

/// 判斷是否為 git 位址；形狀像 git 位址但無法解析時印錯誤並以退出碼 2 結束（不發網路請求）。
fn resolve_git_source(plugin: &str, path_exists: bool) -> Option<git_source::GitSource> {
    git_source::classify(plugin, path_exists).unwrap_or_else(|e| {
        // 明顯是本機路徑的寫法：指出路徑不存在，而不是 git 位址格式錯誤。
        if ["./", "../", "/", "~/"].iter().any(|prefix| plugin.starts_with(prefix)) {
            eprintln!("Error: PLG_INSTALL_PATH_NOT_FOUND 本機路徑不存在：{}", printable(plugin));
        } else {
            eprintln!("{e}");
        }
        std::process::exit(2);
    })
}

fn parse_plugin_spec(spec: &str) -> (String, String) {
    // 網址中的 `@` 不是 marketplace 分隔符
    if archive::is_url(spec) {
        return (archive::url_name(spec), "default".to_string());
    }
    // 支援 name@marketplace；若無 @ 則 source 預設為 "default"
    if let Some(at) = spec.rfind('@') {
        let name = spec[..at].to_string();
        let source = spec[at + 1..].to_string();
        if name.is_empty() {
            (spec.to_string(), "default".to_string())
        } else {
            (name, source)
        }
    } else {
        (spec.to_string(), "default".to_string())
    }
}

mod archive;
pub(super) mod git_install;
pub(super) mod git_source;
pub(super) mod known_marketplace;

use archive::Archive;
use git_install::Placed;
use known_marketplace::is_plugin_in_marketplace;

#[cfg(test)]
mod tests;
