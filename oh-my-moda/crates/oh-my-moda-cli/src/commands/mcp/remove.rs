use super::config::{load_scope, load_user_new_only, load_user_scope, remove_from_old_user_config, save_scope, scope_location, Scope};
use anyhow::{bail, Context, Result};

pub(crate) fn run(name: String, scope: Option<String>) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let scope = match scope {
        Some(s) => Some(Scope::from_str(&s)?),
        None => None,
    };

    // 未指定 scope 時，從實際擁有該伺服器的 scope 移除（依序檢查 local、project、user）。
    let scopes_to_try = match scope {
        Some(s) => vec![s],
        None => vec![Scope::Local, Scope::Project, Scope::User],
    };

    let mut removed_from = None;
    for s in scopes_to_try {
        let location = scope_location(s, &cwd);
        match s {
            Scope::User => {
                // user scope 可見集合含舊檔相容讀取（~/.claude/mcp.json）；寫入只碰新位置，
                // 舊檔同名條目一併移除，不自動遷移。
                let visible = load_user_scope(&cwd)?;
                if !visible.contains_key(&name) {
                    continue;
                }
                let mut servers = load_user_new_only(&cwd)?;
                servers.remove(&name);
                save_scope(s, &cwd, &servers)
                    .with_context(|| format!("failed to update MCP config {}", location))?;
                remove_from_old_user_config(&name, &cwd)?;
                removed_from = Some((s, location));
                break;
            }
            _ => {
                let mut servers = load_scope(s, &cwd)?;
                if servers.remove(&name).is_some() {
                    save_scope(s, &cwd, &servers)
                        .with_context(|| format!("failed to update MCP config {}", location))?;
                    removed_from = Some((s, location));
                    break;
                }
            }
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
        path
    );
    Ok(())
}
