use super::hook_notice;
use super::state::{find_plugin, load_registry, save_registry};
use oh_my_moda_config::printable::printable;

/// 刪除外掛資料目錄 `~/.ommd/plugins/data/<id>`（SA-348 裁決 4、FR-311-07）。路徑只由 `data_id` 規則算出；
/// 目錄若是符號連結，只移除連結，不動連結指向的目標。`update` 不呼叫此函式，資料保留。
/// `kept_ids` 為解除安裝後仍登記的外掛資料 id：`a.b` 與 `a-b` 換算後相同時，不刪除另一個外掛的資料（不警告）。
fn remove_data_dir(name: &str, kept_ids: &[String]) {
    let id = oh_my_moda_agent::plugin::data_id(name, true);
    if kept_ids.contains(&id) {
        return;
    }
    let Some(dir) = oh_my_moda_agent::plugin::data_dir_for(&id) else {
        return;
    };
    let Ok(meta) = std::fs::symlink_metadata(&dir) else {
        return;
    };
    let removed = if meta.file_type().is_symlink() {
        std::fs::remove_file(&dir)
    } else {
        std::fs::remove_dir_all(&dir)
    };
    if let Err(e) = removed {
        eprintln!("Warning: 外掛 '{}' 的資料目錄清理失敗：{e}", printable(name));
    }
}

/// `--purge` 只為相容而接受，行為相同。
pub(crate) fn run(plugin: String, _purge: bool) {
    let mut reg = match load_registry() {
        Ok(reg) => reg,
        Err(e) => {
            eprintln!("Error: PLG_UNINSTALL_READ 讀取外掛註冊失敗：{e}");
            std::process::exit(1);
        }
    };

    let Some(pos) = find_plugin(&reg, &plugin) else {
        eprintln!("Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 '{}'", printable(&plugin));
        std::process::exit(1);
    };
    let removed = reg.plugins.remove(pos);

    if let Err(e) = save_registry(&reg) {
        eprintln!("Error: PLG_UNINSTALL_SAVE 儲存外掛註冊失敗：{e}");
        std::process::exit(1);
    }
    let kept_ids: Vec<String> = reg.plugins.iter().map(|p| oh_my_moda_agent::plugin::data_id(&p.name, true)).collect();
    remove_data_dir(&removed.name, &kept_ids);
    hook_notice::in_flight_note(removed.path.as_deref());

    // FR-063-05、AC-063-05：只移除註冊資訊與資料目錄。`~/.claude/skills/<name>` 不是安裝時寫入的，
    // 是使用者自己的內容，一律不刪。
    println!("已移除外掛 '{}'", printable(&plugin));
    // 不跟隨連結：指向不存在目標的連結也算使用者的內容。
    // 舊紀錄可能有 `.`、`..` 或含分隔字元的名稱：這種名稱指不到單一技能目錄。
    let plain = !matches!(removed.name.as_str(), "" | "." | "..") && !removed.name.contains(['/', '\\']);
    let skills_dir = dirs::home_dir().filter(|_| plain).map(|home| home.join(".claude").join("skills").join(&removed.name));
    if skills_dir.is_some_and(|dir| std::fs::symlink_metadata(dir).is_ok()) {
        println!("~/.claude/skills/{} 是你自己的內容，沒有刪除", printable(&removed.name));
    }
}
