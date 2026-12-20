use crate::*;
use super::state::{save_registry, load_registry, InstalledPlugin};

fn build_agent(args: &Args, mcp_config: &McpConfig) -> Agent {
    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref());
    settings.permissions.mode = oh_my_moda_config::settings::PermissionMode::DontAsk;
    let settings = Arc::new(settings);
    let mut agent = Agent::new(Arc::new(ModaModel::new(
        settings.model_endpoint().unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string()),
        settings.model_api_key()
    ).with_default_model(settings.resolved_model())), settings.clone());
    agent.register_tool(BashTool::new());
    agent.register_tool(ReadTool::new());
    agent.register_tool(WriteTool::new());
    agent.register_tool(EditTool::new());
    agent.register_tool(FsTool::new());
    agent.register_tool(GlobTool::new());
    agent.register_tool(GrepTool::new());
    agent.register_tool(WebFetchTool::new());
    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config.clone(), args.strict_mcp_config, args.restricted));
    agent
}

pub(crate) async fn run(plugin: String, version: Option<String>, force: bool, args: &Args, mcp_config: &McpConfig) {
    let mut agent = build_agent(args, mcp_config);

    // 解析 plugin[@marketplace] 規格
    let (name, source) = parse_plugin_spec(&plugin);
    let version = version.as_deref().unwrap_or("").to_string();

    let plugin_path = std::path::Path::new(&plugin);
    let mut installed_from: Option<String> = None;

    // 本地路徑安裝時，以目錄名稱為外掛名稱（較易於後續 enable/disable/uninstall 指稱）。
    let display_name = if plugin_path.is_dir() {
        plugin_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| name.clone())
    } else {
        name.clone()
    };

    if plugin.starts_with("http://") || plugin.starts_with("https://") {
        installed_from = install_from_url(&plugin).await;
    } else if plugin_path.exists() {
        installed_from = install_from_path(&plugin);
    } else {
        // 純外掛名稱：從市場來源註冊（不下載）
        println!("註冊外掛 '{}'（來源：{}）", name, source);
    }

    // 寫入註冊（冪等：同名外掛重複安裝會更新）
    let mut reg = load_registry().unwrap_or_default();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        .to_string();
    let entry = InstalledPlugin {
        name: display_name.clone(),
        version,
        enabled: true,
        source,
        installed_at: now,
        options: Default::default(),
        redirected_to: None,
    };
    if let Some(pos) = reg.plugins.iter().position(|p| p.name == display_name) {
        reg.plugins[pos] = entry;
        if force {
            println!("Force 重新安裝外掛：{}", name);
        }
    } else {
        reg.plugins.push(entry);
    }
    if let Err(e) = save_registry(&reg) {
        eprintln!("Error: PLG_INSTALL_REGISTRY_WRITE 寫入外掛註冊失敗：{e}");
        std::process::exit(1);
    }

    if let Some(path) = installed_from {
        match agent.load_plugin_dir(&path) {
            Ok(loaded) => println!("已載入 {} 個元件至當前工作階段", loaded),
            Err(e) => eprintln!("Warning: 外掛已註冊但載入失敗：{e}"),
        }
    }

    println!("外掛 '{}' 已安裝並啟用", display_name);
}

async fn install_from_url(plugin: &str) -> Option<String> {
    match oh_my_moda_agent::plugin::download_plugin_url(plugin).await {
        Ok(temp_file) => {
            let plugin_path_str = temp_file.path().to_string_lossy().to_string();
            match oh_my_moda_agent::plugin::validate_plugin_dir(&plugin_path_str) {
                Ok(count) => {
                    println!("✓ 已從 URL 下載並驗證外掛：{} ({} 個元件)", plugin, count);
                    Some(plugin_path_str)
                }
                Err(e) => {
                    eprintln!("Error: PLG_INSTALL_VALIDATE_DOWNLOAD validate 下載的外掛失敗：{e}");
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("Error: PLG_INSTALL_DOWNLOAD 下載外掛失敗 {}：{e}", plugin);
            std::process::exit(1);
        }
    }
}

fn install_from_path(plugin: &str) -> Option<String> {
    match oh_my_moda_agent::plugin::validate_plugin_dir(plugin) {
        Ok(count) => {
            println!("✓ 已驗證本地外掛：{} ({} 個元件)", plugin, count);
            let _ = count;
            Some(plugin.to_string())
        }
        Err(e) => {
            eprintln!("Error: PLG_INSTALL_VALIDATE_PATH 驗證外掛失敗 {}：{e}", plugin);
            std::process::exit(1);
        }
    }
}

fn parse_plugin_spec(spec: &str) -> (String, String) {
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
