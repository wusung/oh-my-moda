//! `plugin init`（REQ-063 FR-063-08、D-267）：建立 `.claude-plugin/plugin.json` 與 `SKILL.md`，結構同 Claude Code。

use crate::args::InitArgs;
use author::Author;
use oh_my_moda_agent::skills::validate_name;
use oh_my_moda_config::printable::{printable, printable_json};
use serde::Serialize;
use std::path::PathBuf;

mod author;
mod files;

const DEFAULT_DESCRIPTION: &str = "A plugin for ommd";

#[derive(Serialize)]
struct PluginManifest<'a> {
    name: &'a str,
    version: &'a str,
    description: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<&'a Author>,
    skills: [&'a str; 1],
}

pub(crate) fn run(args: InitArgs) {
    if let Err(e) = create(&args) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

/// 所有檢查都在寫入之前完成。
fn create(args: &InitArgs) -> Result<(), String> {
    let name = args.name.as_str();
    check_name(name)?;
    let dir = parent(args.directory.as_deref()).join(name);
    let target = files::check(dir, args.force)?;

    let description = args.description.as_deref().unwrap_or(DEFAULT_DESCRIPTION);
    let author = author::resolve(args.author.clone());
    let manifest = PluginManifest { name, version: "0.1.0", description, author: author.as_ref(), skills: ["./"] };
    let manifest = serde_json::to_string_pretty(&manifest).map_err(|e| format!("PLG_INIT_MANIFEST {e}"))?;
    let skill = skill_md(name, description).map_err(|e| format!("PLG_INIT_SKILL {e}"))?;
    target.write(&format!("{manifest}\n"), &skill)?;

    let shown = printable(&target.dir.display().to_string());
    println!("✓ Created plugin '{name}': {shown}");
    println!("  Description: {}", printable(description));
    match &author {
        Some(author) => println!("  Author: {}", printable(&author.to_string())),
        None => println!("  Author: 沒有寫入（沒有 --author，也沒有 git 的 user.name）"),
    }
    println!("  .claude-plugin/plugin.json");
    println!("  SKILL.md{}", if target.keeps_skill { "（已存在，保留原檔）" } else { "" });
    match args.directory {
        None => println!("\nommd 會在下一個會話自動載入。"),
        Some(_) => println!("\n安裝：ommd plugin install {shown}"),
    }
    Ok(())
}

/// 名稱同時是目錄名稱與技能名稱；不符合技能名稱規則的外掛無法載入，也通不過 `plugin validate`。
fn check_name(name: &str) -> Result<(), String> {
    let problem = match validate_name(name) {
        Err(e) => e.to_string(),
        Ok(()) if name.contains("..") => "must not contain \"..\"".to_string(),
        Ok(()) => return Ok(()),
    };
    Err(format!("PLG_INIT_NAME 外掛名稱不能使用：{}", printable(&problem)))
}

/// 外掛目錄的上層；預設為使用者的技能目錄（AC-063-04）。
fn parent(directory: Option<&str>) -> PathBuf {
    match directory {
        Some(dir) => PathBuf::from(dir),
        None => dirs::home_dir().map_or_else(|| PathBuf::from(".skills"), |home| home.join(".claude/skills")),
    }
}

fn skill_md(name: &str, description: &str) -> anyhow::Result<String> {
    // 名稱可能像數字或布林值（`123`、`true`），由 serde_yaml 決定要不要加引號。
    let yaml_name = serde_yaml::to_string(name)?;
    // 說明固定寫成單行：多行的 YAML 區塊中若有 `---`，會被當成 frontmatter 結尾。
    let description = printable_json(&description)?;
    Ok(format!(
        "---\nname: {}\ndescription: {description}\n---\n\n# {name}\n\nThis is a plugin for ommd.\n\n\
         ## Usage\n\nDocumentation for using this plugin goes here.\n",
        yaml_name.trim_end()
    ))
}
