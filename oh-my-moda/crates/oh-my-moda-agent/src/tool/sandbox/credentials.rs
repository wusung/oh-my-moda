//! FR-073-18（SA-340）：預設隱藏的憑證位置。清單一行一筆，一個服務一筆。
//!
//! - [`CATEGORIES`]：服務名稱與相對 HOME 的路徑。
//! - [`Credentials::new`]：依 preset 與**信任來源**（使用者層、`--settings`、managed，以及 `--add-dir`）
//!   算出隱藏、重新開放與可寫的位置。路徑在這裡不解析連結；解析由 `policy.rs` 經 `resolved` 完成。
//! - [`effective_allow_read`]：文字檢查用。專案層的 `allowRead` 若與憑證位置重疊，不生效。

use oh_my_moda_config::permission::normalize_path;
use oh_my_moda_config::settings::sandbox::{CredentialsPreset, SandboxSettings};
use std::path::{Path, PathBuf};

/// (服務名稱, 相對 HOME 的路徑)。啟動提示依此列出實際被隱藏的服務。
pub const CATEGORIES: &[(&str, &[&str])] = &[
    ("SSH", &[".ssh"]),
    ("AWS", &[".aws"]),
    ("Google Cloud", &[".config/gcloud"]),
    ("Azure", &[".azure"]),
    ("Okta", &[".okta"]),
    ("Vault", &[".vault-token"]),
    ("Terraform", &[".terraform.d/credentials.tfrc.json", ".terraformrc"]),
    ("GnuPG", &[".gnupg"]),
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

/// `~/.ssh` 內即使隱藏仍可讀的檔案上限（`*.pub` 依名稱排序取前 100 個）。
const SSH_PUB_LIMIT: usize = 100;

/// 憑證位置的絕對路徑與其服務名稱。
pub fn locations(home: &Path) -> Vec<(&'static str, PathBuf)> {
    CATEGORIES.iter().flat_map(|(service, rels)| rels.iter().map(move |rel| (*service, home.join(rel)))).collect()
}

/// 本次命令的憑證隔離設定（由 [`SandboxSettings`] 與 HOME 算出，路徑未解析連結）。
#[derive(Debug, Default, PartialEq)]
pub struct Credentials {
    /// 隱藏的位置（每個 HOME 各一份）。
    pub hidden: Vec<PathBuf>,
    /// 重新開放的位置：只來自信任來源。`~/.ssh` 內的公開檔也在此列出。
    pub reopened: Vec<PathBuf>,
    /// 信任來源指定可寫、位於隱藏位置內的路徑；不因隱藏而移除可寫。
    pub writable: Vec<PathBuf>,
}

impl Credentials {
    /// `homes`：真正的 HOME 與命令 `HOME`（不同時兩者都算，D-145）。preset 為 `none` 時為空。
    pub fn new(settings: &SandboxSettings, cwd: &Path, homes: &[PathBuf]) -> Self {
        let mut out = Self::default();
        if settings.credentials.preset == Some(CredentialsPreset::Off) {
            return out;
        }
        let add_dirs: Vec<PathBuf> = oh_my_moda_config::add_dir::cli_dirs().to_vec();
        for home in homes {
            let locs: Vec<PathBuf> = locations(home).into_iter().map(|(_, path)| path).collect();
            let covered = |p: &PathBuf| locs.iter().any(|loc| p.starts_with(loc));
            out.hidden.extend(locs.iter().cloned());
            out.reopened.extend(ssh_exceptions(home));
            for text in &settings.trusted.allow_read {
                let path = normalize_path(text.trim(), cwd, Some(home));
                if covered(&path) {
                    out.reopened.push(path);
                }
            }
            // allowWrite 與 --add-dir 指到憑證位置或其內：可讀，也可寫。
            let writes = settings.trusted.allow_write.iter().map(|text| normalize_path(text.trim(), cwd, Some(home))).chain(add_dirs.iter().cloned());
            for path in writes.filter(|p| covered(p)) {
                out.reopened.push(path.clone());
                out.writable.push(path);
            }
        }
        out
    }
}

impl Credentials {
    /// 真正的 HOME 與命令的 `HOME`（由設定改掉時）兩者的憑證設定，合成一份（D-145）。
    pub fn for_command(settings: &SandboxSettings, cwd: &Path, home: Option<&Path>) -> Self {
        let mut homes: Vec<PathBuf> = home.map(Path::to_path_buf).into_iter().collect();
        if let Some(command) = oh_my_moda_config::settings_env::command_home() {
            if !homes.contains(&command) {
                homes.push(command);
            }
        }
        Self::new(settings, cwd, &homes)
    }
}

/// `~/.ssh` 隱藏時仍可讀的檔案：`known_hosts`、`allowed_signers`，與最多 100 個 `*.pub`。
/// 只取一般檔案，不跟隨符號連結（連結指向私鑰就會外洩）。`~/.ssh` 本身不是一般目錄時不列。
fn ssh_exceptions(home: &Path) -> Vec<PathBuf> {
    let dir = home.join(".ssh");
    if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Vec::new();
    }
    let regular = |p: &PathBuf| p.symlink_metadata().is_ok_and(|m| m.is_file());
    let mut out: Vec<PathBuf> = ["known_hosts", "allowed_signers"].iter().map(|name| dir.join(name)).filter(regular).collect();
    let mut pubs: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "pub")).collect())
        .unwrap_or_default();
    pubs.sort();
    out.extend(pubs.into_iter().filter(regular).take(SSH_PUB_LIMIT));
    out
}

/// 有效的 `filesystem.allowRead`（文字檢查用）。與任一憑證位置重疊（位於其內、等於它、或為其上層）的項目，
/// 只有來自信任來源（[`SandboxSettings::trusted`]）時保留；其餘項目照合併結果。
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
