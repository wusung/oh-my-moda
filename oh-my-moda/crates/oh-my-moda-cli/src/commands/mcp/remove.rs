use super::config::{config_path_for_scope, load_config, save_config, Scope};
use anyhow::{bail, Context, Result};

pub(crate) fn run(name: String, scope: Option<String>) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let scope = match scope {
        Some(s) => Some(Scope::from_str(&s)?),
        None => None,
    };

    // 未指定 scope 時，從實際擁有該伺服器的 scope 移除（依序檢查 local 與 user）。
    let scopes_to_try = match scope {
        Some(s) => vec![s],
        None => vec![Scope::Local, Scope::User],
    };

    let mut removed_from = None;
    for s in scopes_to_try {
        let path = config_path_for_scope(s, &cwd);
        let mut servers = load_config(&path)?;
        if servers.remove(&name).is_some() {
            save_config(&path, &servers)
                .with_context(|| format!("failed to update MCP config {}", path.display()))?;
            removed_from = Some((s, path));
            break;
        }
    }

    let Some((s, path)) = removed_from else {
        bail!(
            "找不到 MCP 伺服器 '{}'（FR-066-08：移除時伺服器不存在，回傳非零退出碼）",
            name
        );
    };
    println!(
        "MCP server '{}' 已從 scope={} 移除（檔案：{}）",
        name,
        s.as_str(),
        path.display()
    );
    Ok(())
}
