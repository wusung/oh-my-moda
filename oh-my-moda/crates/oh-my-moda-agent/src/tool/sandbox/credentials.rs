//! FR-073-18（SA-340）：預設隱藏的憑證位置。清單一行一筆，一個服務一筆。
//!
//! 分三段：
//! 1. [`Credentials::new`]：由設定與 HOME 算出**未解析**的候選（位置、信任來源的重新開放、可寫、`.ssh` 公開檔、一般 allowRead）。
//! 2. [`plan`]：由 `policy.rs` 提供解析（登記連結）與存在判斷，依規則決定實際的隱藏、可見、可寫路徑。
//! 3. [`effective_allow_read`]：文字檢查用，專案層 allowRead 指到憑證位置時不生效。

use anyhow::Result;
use oh_my_moda_config::permission::normalize_path;
use oh_my_moda_config::settings::sandbox::{CredentialsPreset, SandboxSettings};
use std::path::{Path, PathBuf};

/// 位置不存在、且在可寫範圍內時，拿什麼擋住沙箱命令建立它（D-433／D-437）。
/// 沒有預設值：新增目錄項目時要加對應的 `Absent` 與 `Mark`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absent {
    /// 不擋：僅隱藏既有內容，不存在時不建立佔位（D-433 未涵蓋、D-437 不再使用）。
    Skip,
    /// 只有擁有者可進入的空目錄（`~/.ssh`、各雲端／憑證目錄）。
    PrivateDir,
    /// JSON 空物件（`.claude/.credentials.json`、`.vault-token`、Terraform credentials.tfrc.json 等）。
    Json,
    /// 一行註解（`.config/ommd/remote-authorized-keys`）。
    Comment,
    /// 沒有任何憑證的 ommd 憑證庫（`.ommd/.credentials.json`、`.moda/auth.json`）。
    Store,
}

/// (服務名稱, 相對 HOME 的路徑與不存在時的佔位)。啟動提示依此列出實際被隱藏的服務。
pub const CATEGORIES: &[(&str, &[(&str, Absent)])] = &[
    ("SSH", &[(".ssh", Absent::PrivateDir)]),
    ("AWS", &[(".aws", Absent::PrivateDir)]),
    ("Google Cloud", &[(".config/gcloud", Absent::PrivateDir)]),
    ("Azure", &[(".azure", Absent::PrivateDir)]),
    ("Okta", &[(".okta", Absent::PrivateDir)]),
    ("Vault", &[(".vault-token", Absent::Json)]),
    (
        "Terraform",
        &[(".terraform.d/credentials.tfrc.json", Absent::Json), (".terraformrc", Absent::Json)],
    ),
    ("GnuPG", &[(".gnupg", Absent::PrivateDir)]),
    ("Claude Code", &[(".claude/.credentials.json", Absent::Json), (".claude/.device-keys.json", Absent::Json)]),
    (
        "ommd",
        &[
            (".ommd/.credentials.json", Absent::Store),
            (".ommd/token.json", Absent::Json),
            (".moda/auth.json", Absent::Store),
            (".claude/mcp-credentials.json", Absent::Json),
            (".config/ommd/remote-authorized-keys", Absent::Comment),
        ],
    ),
];

/// `~/.ssh` 內即使隱藏仍可讀的 `*.pub` 上限（依名稱排序）。
const SSH_PUB_LIMIT: usize = 100;

/// 憑證位置的絕對路徑與其服務名稱。
pub fn locations(home: &Path) -> Vec<(&'static str, PathBuf)> {
    CATEGORIES
        .iter()
        .flat_map(|(service, rels)| rels.iter().map(move |(rel, _)| (*service, home.join(rel))))
        .collect()
}

/// 信任來源指定的一個路徑，與它所屬的憑證位置（皆未解析連結）。
#[derive(Debug, Clone, PartialEq)]
pub struct Reopen {
    pub location: PathBuf,
    pub path: PathBuf,
}

/// 一般 `filesystem.allowRead` 項目（未解析）。`trusted` 為 true 表示使用者層、`--settings` 或 managed 寫的。
#[derive(Debug, Clone, PartialEq)]
pub struct General {
    pub trusted: bool,
    pub path: PathBuf,
}

/// 候選清單（未解析）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Credentials {
    /// 憑證位置（每個 HOME 各一份）。
    pub locations: Vec<PathBuf>,
    /// 各位置所屬的服務名稱（啟動提示用）。
    pub services: Vec<(&'static str, PathBuf)>,
    /// 信任來源要求重新開放的路徑（位於某個憑證位置內或等於它）。
    pub reopened: Vec<Reopen>,
    /// 信任來源指定可寫的路徑（同上範圍；`--add-dir` 也算信任來源）。
    pub writable: Vec<Reopen>,
    /// `~/.ssh` 內的公開檔例外（只取一般檔案，不跟隨連結）。
    pub ssh_visible: Vec<PathBuf>,
    /// 一般 allowRead 項目，供一般 denyRead 範圍內重新開放。
    pub general: Vec<General>,
}

/// [`plan`] 的結果：皆已解析連結，且通過接受規則。
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    /// 沙箱內隱藏的位置（不含已整個重新開放者）。
    pub hidden: Vec<PathBuf>,
    /// 沙箱內唯讀可見的位置（不含可寫者）。
    pub visible: Vec<PathBuf>,
    /// 沙箱內可寫、且位於隱藏範圍內的位置。
    pub writable: Vec<PathBuf>,
    /// 一般 allowRead 通過規則的項目。policy 在算出可寫範圍後才決定是否加入（工作目錄本來就可讀寫，不加唯讀）。
    pub general: Vec<PathBuf>,
}

fn push_unique<T: PartialEq>(list: &mut Vec<T>, item: T) {
    if !list.contains(&item) {
        list.push(item);
    }
}

impl Credentials {
    /// 真正的 HOME 與命令的 `HOME`（由設定改掉時）兩者的候選，合成一份（D-145）。
    /// `homes` 由呼叫端給定，由 [`Credentials::for_command`] 組出。
    pub fn new(settings: &SandboxSettings, cwd: &Path, homes: &[PathBuf]) -> Self {
        let mut out = Self::default();
        let off = settings.credentials.preset == Some(CredentialsPreset::Off);
        let add_dirs: Vec<PathBuf> = oh_my_moda_config::add_dir::cli_dirs().to_vec();
        for home in homes {
            if !off {
                let located = locations(home);
                let locs: Vec<PathBuf> = located.iter().map(|(_, path)| path.clone()).collect();
                for (service, loc) in &located {
                    push_unique(&mut out.services, (*service, loc.clone()));
                }
                let containing = |p: &Path| locs.iter().find(|loc| p.starts_with(loc)).cloned();
                for loc in &locs {
                    push_unique(&mut out.locations, loc.clone());
                }
                for ssh in ssh_exceptions(home) {
                    push_unique(&mut out.ssh_visible, ssh);
                }
                for text in &settings.trusted.allow_read {
                    let path = normalize_path(text.trim(), cwd, Some(home));
                    if let Some(location) = containing(&path) {
                        push_unique(&mut out.reopened, Reopen { location, path });
                    }
                }
                // allowWrite 與 --add-dir 指到憑證位置或其內：可讀，也可寫。
                let writes = settings.trusted.allow_write.iter().map(|text| normalize_path(text.trim(), cwd, Some(home))).chain(add_dirs.iter().cloned());
                for path in writes {
                    if let Some(location) = containing(&path) {
                        push_unique(&mut out.reopened, Reopen { location: location.clone(), path: path.clone() });
                        push_unique(&mut out.writable, Reopen { location, path });
                    }
                }
            }
            for text in &settings.filesystem.allow_read {
                let path = normalize_path(text.trim(), cwd, Some(home));
                let trusted = settings.trusted.allow_read.iter().any(|t| t == text);
                push_unique(&mut out.general, General { trusted, path });
            }
        }
        out
    }

    /// 同 [`Credentials::new`]，HOME 取真正的 HOME 與 `command_home()`。
    pub fn for_command(settings: &SandboxSettings, cwd: &Path, home: Option<&Path>) -> Self {
        let mut homes: Vec<PathBuf> = home.map(Path::to_path_buf).into_iter().collect();
        if let Some(command) = oh_my_moda_config::settings_env::command_home() {
            push_unique(&mut homes, command);
        }
        Self::new(settings, cwd, &homes)
    }
}

/// 接受一個信任來源的路徑：解析後仍在**同一個**憑證位置內、不落在其他憑證位置（擋下 `~/.aws -> ~/.ssh` 一類的換連結）、
/// 且存在。回傳 (位置索引, 解析後路徑)。
fn accepted(r: &Reopen, cred: &Credentials, res_locs: &[PathBuf], resolve: &mut dyn FnMut(&Path) -> Result<PathBuf>, exists: &dyn Fn(&Path) -> bool) -> Result<Option<(usize, PathBuf)>> {
    let Some(idx) = cred.locations.iter().position(|l| *l == r.location) else { return Ok(None) };
    let path = resolve(r.path.as_path())?;
    let inside_own = path.starts_with(&res_locs[idx]);
    let in_other = res_locs.iter().enumerate().any(|(j, loc)| j != idx && path.starts_with(loc));
    Ok((inside_own && !in_other && exists(&path)).then_some((idx, path)))
}

/// 計算沙箱內的隱藏、可見與可寫位置。
/// - `resolve`：policy 的解析（登記連結）；`exists`：路徑是否存在（不存在的不掛載，否則命令整個失敗）。
/// - `user_denied`：使用者自己的 denyRead（已解析）。最深的 denyRead 涵蓋路徑時，路徑須嚴格更深才開放（denyRead 優先）。
/// - `cred_hidden`：憑證位置（已解析，含會話記憶的舊位置）。
pub fn plan(
    cred: &Credentials,
    resolve: &mut dyn FnMut(&Path) -> Result<PathBuf>,
    exists: &dyn Fn(&Path) -> bool,
    user_denied: &[PathBuf],
    cred_hidden: &[PathBuf],
) -> Result<Plan> {
    let res_locs: Vec<PathBuf> = cred.locations.iter().map(|l| resolve(l.as_path())).collect::<Result<_>>()?;
    let reopen_ok = |p: &Path| user_denied.iter().filter(|d| p.starts_with(d)).map(|d| d.components().count()).max().map_or(true, |d| p.components().count() > d);
    let mut out = Plan::default();
    let mut whole: Vec<PathBuf> = Vec::new();
    for r in &cred.reopened {
        let Some((idx, path)) = accepted(r, cred, &res_locs, resolve, exists)? else { continue };
        if !reopen_ok(&path) {
            continue;
        }
        if path == res_locs[idx] {
            push_unique(&mut whole, path.clone()); // 整個位置重新開放：不再隱藏
        }
        push_unique(&mut out.visible, path);
    }
    out.hidden = cred_hidden.iter().filter(|h| !whole.contains(h)).cloned().collect();
    for w in &cred.writable {
        if let Some((_, path)) = accepted(w, cred, &res_locs, resolve, exists)? {
            push_unique(&mut out.writable, path);
        }
    }
    for file in &cred.ssh_visible {
        let path = resolve(file.as_path())?;
        if exists(&path) && !user_denied.iter().any(|d| path.starts_with(d)) && out.hidden.iter().any(|h| path.starts_with(h)) {
            push_unique(&mut out.visible, path);
        }
    }
    for general in &cred.general {
        let path = resolve(general.path.as_path())?;
        // 解析後位於任一憑證位置內（含相等）：一律不採用，不論信任來源（重新開放由 reopened 處理）。
        if res_locs.iter().any(|loc| path.starts_with(loc)) {
            continue;
        }
        // 憑證位置的上層：只有信任來源可以（非信任來源不得打開其內的位置）。
        let ancestor = res_locs.iter().any(|loc| loc.starts_with(&path));
        let covered = user_denied.iter().any(|d| path.starts_with(d));
        if (general.trusted || !ancestor) && covered && exists(&path) && reopen_ok(&path) {
            push_unique(&mut out.general, path);
        }
    }
    out.visible.retain(|v| !out.writable.contains(v));
    Ok(out)
}

impl Credentials {
    /// 被隱藏的位置：沒有整個被信任來源重新開放的部分（近似，實際結果以 [`plan`] 為準）。
    pub fn hidden_locations(&self) -> Vec<PathBuf> {
        let whole: Vec<&PathBuf> = self.reopened.iter().filter(|r| r.path == r.location).map(|r| &r.location).collect();
        self.locations.iter().filter(|loc| !whole.contains(loc)).cloned().collect()
    }

    /// 需要在不存在時擋住建立的位置（D-433／D-437）。信任來源明列可寫的位置不列。
    pub fn placeholders(&self) -> impl Iterator<Item = (&Path, Absent)> {
        let listed = |loc: &PathBuf| self.writable.iter().any(|w| w.location == *loc && w.path == *loc);
        let kind = |loc: &PathBuf| {
            CATEGORIES
                .iter()
                .flat_map(|(_, rels)| rels.iter())
                .find(|(rel, _)| loc.ends_with(rel))
                .map_or(Absent::Skip, |(_, absent)| *absent)
        };
        self.locations
            .iter()
            .filter(move |loc| !listed(loc))
            .map(move |loc| (loc.as_path(), kind(loc)))
            .filter(|(_, absent)| *absent != Absent::Skip)
    }

    /// 啟動提示（FR-073-18）：列出實際存在且被隱藏的服務。沒有時回傳 `None`。
    pub fn startup_hint(&self, exists: &dyn Fn(&Path) -> bool) -> Option<String> {
        let hidden = self.hidden_locations();
        let mut names: Vec<&str> = Vec::new();
        for (service, loc) in &self.services {
            if hidden.contains(loc) && exists(loc) && !names.contains(service) {
                names.push(service);
            }
        }
        (!names.is_empty()).then(|| hint_text(&names))
    }
}

/// 啟動提示文字（比照 Claude Code；服務名稱只列實際被隱藏的）。
pub fn hint_text(services: &[&str]) -> String {
    format!(
        "Sandboxed commands can't read your {} credentials by default. To allow one, add its path (such as ~/.aws) \
         to sandbox.filesystem.allowRead in your user settings. To allow all, set sandbox.credentials.preset to \"none\" there.",
        services.join(", ")
    )
}

/// 寫入附註（FR-073-18，裁決 10）：沙箱內命令失敗，且輸出含某個被隱藏位置的路徑時才附加。
/// 不回顯輸出的內容，只說明處理方式。
pub fn failure_note(output: &str, hidden: &[PathBuf]) -> Option<String> {
    // 每一處出現都要檢查：後面緊接路徑名字元（如 `.aws-sam`、`.aws.bak`）時，不算提到該位置。
    let mentions = |needle: &str| {
        output.match_indices(needle).any(|(at, _)| {
            let next = output[at + needle.len()..].chars().next();
            !next.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        })
    };
    hidden
        .iter()
        .any(|p| mentions(p.to_string_lossy().as_ref()))
        .then(|| {
            "看似不存在的檔案可能存在：憑證位置預設隱藏，沙箱內看不到它；在沙箱外寫入可能覆蓋它。\
             須先告知使用者並等待回答，不要改在沙箱外寫入。"
                .to_string()
        })
}

/// `~/.ssh` 內可讀的檔案：`known_hosts`、`allowed_signers`，與最多 100 個 `*.pub`。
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

/// 有效的 `filesystem.allowRead`（文字檢查用）。與任一憑證位置重疊（位於其內、等於它、或是其上層）的項目，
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
