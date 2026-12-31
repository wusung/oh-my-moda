//! 代理定義檔（`.claude/agents/*.md`，REQ-332 第 1 批）的載入。
//!
//! 流程：找出各層的 `.claude/agents` 目錄（[`scan`]）→ 解析 frontmatter 並轉成 `AgentType`
//! （[`parse`]，欄位驗證與 `--agents` 共用）→ 依優先序決定每個名稱的贏家（[`load`]）→
//! 再依 `--agents` 的名稱過濾登記清單（[`select`]）。純本地運算，不執行任何檔案內容。
//! 單一檔案有問題只略過該檔（FR-332-03），不影響其他代理。

use crate::skill_catalog::project_dirs;
use oh_my_moda_config::printable::is_unprintable;
use oh_my_moda_config::settings::PermissionMode;
use oh_my_moda_config::trust::{self, TrustLevel};
use crate::subagent::{AgentType, SubagentManager, startup::Instructions};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

mod parse;
mod scan;
#[cfg(test)]
mod tests;

/// managed 代理目錄的正式位置（REQ-332 OQ-3）。不提供環境變數覆寫，避免使用者繞過管理設定。
pub const MANAGED_AGENTS_DIR: &str = "/etc/oh-my-moda/.claude/agents";

/// 代理定義來源目錄；由呼叫方傳入，測試才不必碰真實 HOME 或 `/etc`。
#[derive(Debug, Clone, Default)]
pub struct AgentDirs {
    /// managed 目錄，正式版為 `/etc/oh-my-moda/.claude/agents`（FR-332-01）。
    pub managed: Option<PathBuf>,
    /// 使用者家目錄；使用者層為 `<home>/.claude/agents`（需 `include_user`）。
    pub home: Option<PathBuf>,
    /// 工作目錄；往上到 repo 根（含 `.git`）的每個 `.claude/agents` 為專案層。
    pub cwd: PathBuf,
    /// `--add-dir` 的目錄；每個目錄的 `.claude/agents` 排在專案層之後。
    pub add_dirs: Vec<PathBuf>,
    /// 是否納入專案層（含 `--add-dir`）；`--setting-sources` 未含 `project` 時為 false（A10）。
    pub include_project: bool,
    /// 是否納入使用者層；`--setting-sources` 未含 `user` 時為 false（A10）。
    /// 家目錄仍不會被當成專案層，與此旗標無關。
    pub include_user: bool,
}

/// 來源層（優先序由高到低：managed、`--agents`、專案、使用者、內建）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Managed,
    Project,
    User,
}

/// 某層中勝出的代理定義。
#[derive(Debug, Clone)]
pub struct Winner {
    pub layer: Layer,
    pub path: PathBuf,
    /// `.claude/agents` 所屬的資料夾；信任以它判定（FR-332-13）。
    pub folder: PathBuf,
    pub agent: AgentType,
}

/// 被略過的檔案與原因（`ommd doctor` 與 debug log 使用，FR-332-03）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub path: PathBuf,
    pub reason: String,
}

/// [`load`] 的結果。`warnings` 需印到 stderr（各一次）；`skipped` 只記錄。
#[derive(Debug, Default)]
pub struct Loaded {
    /// 每個代理名稱至多一筆，已依 managed > 專案（近者優先）> 使用者 決定。
    pub winners: Vec<Winner>,
    pub warnings: Vec<String>,
    pub skipped: Vec<Skipped>,
}

/// 掃描並解析所有來源，依優先序去重。
pub fn load(dirs: &AgentDirs) -> Loaded {
    let mut out = Loaded::default();
    let mut seen: HashSet<String> = HashSet::new();
    for (layer, root) in roots(dirs) {
        let folder = root.ancestors().nth(2).unwrap_or(&root).to_path_buf();
        let found = load_root(&root, &mut out);
        for (name, (path, mut agent)) in found {
            // FR-332-16：managed 目錄的代理連 managed 的 `claudeMd` 也不載入。
            if layer == Layer::Managed && agent.instructions == Instructions::ManagedOnly {
                agent.instructions = Instructions::None;
            }
            if seen.insert(name) {
                out.winners.push(Winner { layer, path, folder: folder.clone(), agent });
            }
        }
    }
    out
}

/// 載入並登記到 `manager`（REQ-332）：只登記 [`select`] 的結果，內建與 `--agents` 之外的代理會被覆寫。
/// 回傳要印到 stderr 的警告（每則已經 [`clean`]）；略過原因只記錄在 [`Loaded::skipped`]。
pub fn register_into(manager: &SubagentManager, dirs: &AgentDirs) -> Vec<String> {
    // `--agents` 已先登記；其名稱是非內建的代理。
    let agents_names: HashSet<String> = manager
        .list_agent_types()
        .into_iter()
        .filter(|t| !t.is_builtin)
        .map(|t| t.name)
        .collect();
    let loaded = load(dirs);
    let mut warnings = loaded.warnings.clone();
    for mut winner in select(&loaded, &agents_names) {
        warnings.extend(restrict_mode(&mut winner, trust::level));
        warnings.extend(restrict_mcp(&mut winner, trust::level));
        warnings.extend(restrict_hooks(&mut winner, trust::level));
        winner.agent.from_repo = winner.layer == Layer::Project;
        manager.register_agent_type(winner.agent);
    }
    warnings
}

/// 專案層（含 `--add-dir`）的代理檔只有在所屬資料夾確切受信任時，才能用 `permissionMode` 放寬權限（FR-332-13）。
/// 不放寬的模式逐一列出，其餘一律要求信任，之後新增的模式不會漏掉。回傳要印的警告。
fn restrict_mode(winner: &mut Winner, level: impl Fn(&Path) -> TrustLevel) -> Option<String> {
    let mode = winner.agent.permission_mode?;
    let harmless = matches!(mode, PermissionMode::Manual | PermissionMode::Plan | PermissionMode::DontAsk);
    if winner.layer != Layer::Project || harmless || level(&winner.folder) == TrustLevel::Exact {
        return None;
    }
    winner.agent.permission_mode = None;
    let name = serde_json::to_value(mode).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    Some(clean(&format!(
        "warning: 代理檔 {} 的 permissionMode: {name} 未套用，沿用主會話的權限模式：資料夾 {} 未受信任（要套用，請把該路徑加入 ~/.config/ommd/trusted-folders）",
        winner.path.display(),
        winner.folder.display()
    )))
}

/// 專案層（含 `--add-dir`）代理檔的 `hooks`，只有所屬資料夾本身受信任時才保留（SA-392）。
/// 不受信任時清空 `groups`，代理照常載入；執行端因此不會觸發該代理的 hook。回傳要印的警告。
fn restrict_hooks(winner: &mut Winner, level: impl Fn(&Path) -> TrustLevel) -> Option<String> {
    if winner.layer != Layer::Project
        || winner.agent.hooks.groups.is_empty()
        || level(&winner.folder) == TrustLevel::Exact
    {
        return None;
    }
    let mut skipped: Vec<String> = std::mem::take(&mut winner.agent.hooks.groups).into_iter().map(|(e, _)| e).collect();
    skipped.sort();
    skipped.dedup();
    Some(clean(&format!(
        "warning: 代理檔 {} 的 hook 事件 {} 已略過：資料夾 {} 未受信任（要套用，請把該路徑加入 ~/.config/ommd/trusted-folders）",
        winner.path.display(),
        skipped.join("、"),
        winner.folder.display()
    )))
}

/// 專案層（含 `--add-dir`）代理檔的內嵌 MCP 伺服器，只有所屬資料夾本身受信任時才保留（FR-332-14）。
/// 以名稱引用的伺服器不受影響。回傳要印的警告。
fn restrict_mcp(winner: &mut Winner, level: impl Fn(&Path) -> TrustLevel) -> Option<String> {
    let inline = &mut winner.agent.mcp.inline.servers;
    if winner.layer != Layer::Project || inline.is_empty() || level(&winner.folder) == TrustLevel::Exact {
        return None;
    }
    let skipped: Vec<String> = std::mem::take(inline).into_keys().collect();
    Some(clean(&format!(
        "warning: 代理檔 {} 的內嵌 MCP 伺服器 {} 已略過：資料夾 {} 未受信任（要啟用，請把該路徑加入 ~/.config/ommd/trusted-folders）",
        winner.path.display(),
        skipped.join("、"),
        winner.folder.display()
    )))
}

/// 依 FR-332-02 決定實際登記的清單：managed 一律採用（覆蓋 `--agents`）；
/// 專案與使用者層若與 `--agents` 同名則略過（A2）。內建代理由登記的覆寫關係處理（A3）。
pub fn select(loaded: &Loaded, agents_names: &HashSet<String>) -> Vec<Winner> {
    loaded
        .winners
        .iter()
        .filter(|w| w.layer == Layer::Managed || !agents_names.contains(&w.agent.name))
        .cloned()
        .collect()
}

/// 各層的 `.claude/agents` 根，依優先序排列。
fn roots(dirs: &AgentDirs) -> Vec<(Layer, PathBuf)> {
    let mut out = Vec::new();
    if let Some(managed) = &dirs.managed {
        out.push((Layer::Managed, managed.clone()));
    }
    // 工作目錄往上到 repo 根；家目錄本身屬於使用者層，不重複當成專案層。
    // `--restricted` 不探索使用者與專案的代理檔（SA-050）。
    let restricted = oh_my_moda_config::restricted::active();
    if dirs.include_project && !restricted {
        let projects = project_dirs(&dirs.cwd).into_iter().chain(dirs.add_dirs.iter().cloned());
        for base in projects.filter(|b| Some(b) != dirs.home.as_ref()) {
            out.push((Layer::Project, base.join(".claude").join("agents")));
        }
    }
    if let (true, Some(home)) = (dirs.include_user && !restricted, &dirs.home) {
        out.push((Layer::User, home.join(".claude").join("agents")));
    }
    // 同一目錄只走一次（例如 `--add-dir` 與工作目錄相同），避免重複警告；保留較高優先的一筆。
    let mut seen: HashSet<PathBuf> = HashSet::new();
    out.retain(|(_, root)| seen.insert(root.clone()));
    out
}

/// 單一根內的結果：名稱 → (檔案, 定義)。同一根內同名時依路徑排序取最後者，並警告一次。
/// 用 `BTreeMap` 讓輸出順序固定（依名稱）。
fn load_root(root: &Path, out: &mut Loaded) -> BTreeMap<String, (PathBuf, AgentType)> {
    let mut local: BTreeMap<String, (PathBuf, AgentType)> = BTreeMap::new();
    let mut warned: HashSet<String> = HashSet::new();
    let found = scan::collect(root);
    if found.truncated {
        out.warnings.push(clean(&format!(
            "warning: {} 的項目超過 {} 個，停止掃描，之後的代理檔未載入",
            root.display(),
            scan::MAX_ENTRIES
        )));
    }
    for path in found.files {
        let text = match scan::read_capped(&path) {
            Ok(text) => text,
            Err(reason) => {
                out.skipped.push(Skipped { path, reason: clean(&reason) });
                continue;
            }
        };
        match parse::parse_file(&path, &text) {
            parse::Outcome::Agent { agent, warnings } => {
                out.warnings.extend(warnings.iter().map(|w| clean(w)));
                let name = agent.name.clone();
                if let Some((prev, _)) = local.insert(name.clone(), (path.clone(), agent)) {
                    if warned.insert(name.clone()) {
                        out.warnings.push(clean(&format!(
                            "warning: 代理 '{name}' 在 {} 有多個同名檔案，採用 {}（依路徑排序最後者），忽略 {}",
                            root.display(),
                            path.display(),
                            prev.display()
                        )));
                    }
                }
            }
            parse::Outcome::Silent => {}
            parse::Outcome::Skipped(reason) => {
                out.skipped.push(Skipped { path, reason: clean(&reason) })
            }
        }
    }
    local
}

impl Skipped {
    /// 印到終端機或寫入 `doctor`、debug log 時用的路徑文字（經 [`clean`]）。
    pub fn path_text(&self) -> String {
        clean(&self.path.display().to_string())
    }
}

/// 所有會印到終端機或寫入 `doctor` 的文字都經過這裡：換行與 Tab 換成空白，
/// 其他不可印字元（ESC、雙向控制等）移除，連續空白合併，前後修剪。
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for c in text.chars() {
        if matches!(c, ' ' | '\n' | '\t') {
            pending_space = true;
            continue;
        }
        if is_unprintable(c) {
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(' ');
        }
        pending_space = false;
        out.push(c);
    }
    out
}
