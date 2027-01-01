use super::config::{load_user_scope, remove_entry, remove_old_user_entry, scope_location, Scope};
use anyhow::{bail, Result};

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
        let removed = if s == Scope::User {
            // 先讀兩個檔：任一檔損壞就在寫入前失敗，舊檔有項目時印 deprecation。
            load_user_scope(&cwd)?;
            // 舊檔（~/.claude/mcp.json）的同名條目一併移除，否則移除後會再出現。
            let in_new = remove_entry(s, &cwd, &name)?;
            let in_old = remove_old_user_entry(&name)?;
            in_new || in_old
        } else {
            remove_entry(s, &cwd, &name)?
        };
        if removed {
            removed_from = Some((s, scope_location(s, &cwd)));
            break;
        }
    }

    let Some((s, path)) = removed_from else {
        // 已安裝外掛附的伺服器不可直接移除；改用 plugin disable/uninstall。
        if let Some(plugin) = name.strip_prefix("plugin:").and_then(|s| s.split(':').next()) {
            if !plugin.is_empty() {
                bail!(
                    "由外掛 '{plugin}' 提供；請執行 ommd plugin disable {plugin} 或 ommd plugin uninstall {plugin}"
                );
            }
        }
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
