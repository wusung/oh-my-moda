//! FR-073-18（SA-340）：預設隱藏的憑證位置。清單一行一筆，依類別分組。
//!
//! - [`CATEGORIES`]：類別名稱與相對 HOME 的路徑（`.ssh` 整個隱藏，例外由掛載層以 Visible 掛回）。
//! - [`effective_allow_read`]：專案層（非信任來源）的 `allowRead` 若與憑證位置重疊，不生效。
//!   文字檢查與作業系統層都使用它的結果。

use oh_my_moda_config::permission::normalize_path;
use oh_my_moda_config::settings::sandbox::SandboxSettings;
use std::path::{Path, PathBuf};

/// (類別名稱, 相對 HOME 的路徑)。
pub const CATEGORIES: &[(&str, &[&str])] = &[
    ("SSH", &[".ssh"]),
    ("AWS、Google Cloud、Azure、Okta", &[".aws", ".config/gcloud", ".azure", ".okta"]),
    ("Vault、Terraform、GnuPG", &[".vault-token", ".terraform.d/credentials.tfrc.json", ".terraformrc", ".gnupg"]),
    ("Claude Code", &[".claude/.credentials.json", ".claude/.device-keys.json"]),
    (
        "ommd",
        &[
            ".ommd/.credentials.json",
            ".ommd/token.json",
            ".moda/auth.json",
            ".claude/mcp-credentials.json",
            ".config/ommd/remote-authorized-keys",
        ],
    ),
];

/// 憑證位置的絕對路徑與其類別名稱。
pub fn locations(home: &Path) -> Vec<(&'static str, PathBuf)> {
    CATEGORIES.iter().flat_map(|(category, rels)| rels.iter().map(move |rel| (*category, home.join(rel)))).collect()
}

/// 有效的 `filesystem.allowRead`。與任一憑證位置重疊（位於其內、等於它、或是其上層）的項目，
/// 只有來自信任來源（[`SandboxSettings::trusted`]）時才保留；其餘項目照合併結果。
/// 沙箱是否啟用不影響此判斷：文字檢查在沙箱停用時也會執行。
pub fn effective_allow_read(settings: &SandboxSettings, cwd: &Path, home: Option<&Path>) -> Vec<String> {
    let Some(home) = home else { return settings.filesystem.allow_read.clone() };
    let guarded: Vec<PathBuf> = locations(home).into_iter().map(|(_, path)| path).collect();
    settings
        .filesystem
        .allow_read
        .iter()
        .filter(|item| {
            if settings.trusted.allow_read.iter().any(|t| t == *item) {
                return true;
            }
            let path = normalize_path(item.trim(), cwd, Some(home));
            !guarded.iter().any(|g| path.starts_with(g) || g.starts_with(&path))
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests;
