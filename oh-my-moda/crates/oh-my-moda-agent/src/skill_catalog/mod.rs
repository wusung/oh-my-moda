//! 技能目錄（REQ-291）：彙整使用者、專案、自訂命令、外掛、內建五種來源。
//!
//! 唯讀；只解析 SKILL.md／命令檔，不執行任何腳本。項目順序固定（來源依 [`SkillSource`]
//! 宣告順序，同來源依名稱），同名只留優先者。`Skill` 工具用它解析名稱，技能清單由
//! [`SkillCatalog::entries`] 產生。單一檔案損壞只略過該項並記入 [`SkillCatalog::warnings`]。

mod frontmatter;
mod sources;
pub(crate) use sources::entry_at;

pub use sources::{PluginSkills, SkillRoots};
/// 工作目錄往上到 repo 根的目錄（近者在前）；代理定義檔（REQ-332）共用。
pub(crate) use sources::project_dirs;

use oh_my_moda_config::settings::{SkillOverride, SkillOverrides};
use std::collections::HashSet;
use std::path::PathBuf;

/// 技能來源；宣告順序即清單順序，也是同名時的優先序。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SkillSource {
    /// `~/.claude/skills`
    User,
    /// `.claude/skills`（起始目錄往上到 repo 根），其次為設定 `skills.paths`
    Project,
    /// `.claude/commands`（使用者優先於專案）
    Command,
    /// 外掛；名稱含 `<外掛>:` 前綴
    Plugin,
    /// ommd 內建
    Builtin,
}

/// 目錄中的一個技能。
#[derive(Debug, Clone)]
pub struct SkillEntry {
    /// 可呼叫的名稱：目錄名、命令路徑（`sub:cmd`）或 `<外掛>:<目錄名>`。
    pub name: String,
    /// frontmatter `name` 與目錄名不同時的另一個可呼叫名稱（外掛技能含前綴）。
    pub alias: Option<String>,
    pub source: SkillSource,
    /// 來自專案的技能或命令；資料夾未受信任時不執行其內嵌命令（FR-302-10）。
    pub from_project: bool,
    /// frontmatter `description` 原文（未截斷、未轉義）。
    pub description: Option<String>,
    pub when_to_use: Option<String>,
    pub disable_model_invocation: bool,
    pub user_invocable: bool,
    /// frontmatter `allowed-tools`；空＝未宣告。
    pub allowed_tools: Vec<String>,
    /// frontmatter `arguments`：具名參數，依序對應（FR-302-09）。
    pub arguments: Vec<String>,
    /// 內文可用的 `${名稱}` 與它的值（FR-302-08）。
    pub variables: Vec<(&'static str, String)>,
    /// `skillOverrides` 的效果；外掛技能一律為 `On`。
    pub skill_override: SkillOverride,
    /// 技能目錄（命令檔為其所在目錄）。
    pub dir: PathBuf,
    /// frontmatter 之後的內文（已去除前後空白）。
    pub body: String,
}

impl SkillEntry {
    /// 清單顯示名稱：`目錄名`，或 frontmatter `name` 不同時的 `目錄名 (name)`。
    pub fn display_name(&self) -> String {
        match &self.alias {
            Some(alias) => format!("{} ({})", self.name, unqualified(alias)),
            None => self.name.clone(),
        }
    }

    /// 除本名外，使用者可能用來指稱此技能的名稱（別名、省略外掛前綴的名稱）。
    pub fn other_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.alias.iter().cloned().collect();
        if self.source == SkillSource::Plugin {
            names.extend(self.short_names().map(str::to_string));
        }
        names
    }

    fn short_names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.name.as_str()).chain(self.alias.as_deref()).map(unqualified)
    }
}

/// 去除 `<外掛>:` 前綴。
fn unqualified(name: &str) -> &str {
    name.split_once(':').map_or(name, |(_, rest)| rest)
}

/// 有序、去重的技能目錄。
#[derive(Debug, Clone, Default)]
pub struct SkillCatalog {
    entries: Vec<SkillEntry>,
    warnings: Vec<String>,
}

impl SkillCatalog {
    /// 從磁碟載入所有來源。
    pub fn load(roots: &SkillRoots, overrides: &SkillOverrides) -> Self {
        let mut warnings = Vec::new();
        let mut entries = sources::collect(roots, &mut warnings);
        // 穩定排序：同來源同名時保留 collect 的先後（近的專案目錄優先）。
        entries.sort_by(|a, b| (a.source, &a.name).cmp(&(b.source, &b.name)));
        entries.iter_mut().for_each(|e| e.variables.extend(roots.variables.iter().cloned()));
        let mut seen = HashSet::new();
        entries.retain(|e| seen.insert(e.name.clone()));
        for e in entries.iter_mut().filter(|e| e.source != SkillSource::Plugin) {
            let hit = overrides.get(&e.name).or_else(|| e.alias.as_ref().and_then(|a| overrides.get(a)));
            e.skill_override = hit.copied().unwrap_or_default();
        }
        Self { entries, warnings }
    }

    /// 全部技能，順序固定；含不可由模型呼叫者，由使用端依旗標與 `skill_override` 過濾。
    pub fn entries(&self) -> &[SkillEntry] {
        &self.entries
    }

    /// 被略過的技能檔與原因。
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// 解析名稱：本名 → 別名 → 省略外掛前綴（僅在不重複時）。
    pub fn resolve(&self, name: &str) -> Option<&SkillEntry> {
        let exact = self.entries.iter().find(|e| e.name == name);
        exact.or_else(|| self.entries.iter().find(|e| e.alias.as_deref() == Some(name))).or_else(|| {
            let mut hits = self
                .entries
                .iter()
                .filter(|e| e.source == SkillSource::Plugin && e.short_names().any(|n| n == name));
            hits.next().filter(|_| hits.next().is_none())
        })
    }

    /// 裸名若對應多個外掛技能，回傳那些限定名（名稱順序固定），供 `Skill` 工具回報歧義。
    pub(crate) fn ambiguous_plugin_names(&self, name: &str) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.source == SkillSource::Plugin)
            .filter(|e| e.short_names().any(|n| n == name))
            .map(|e| e.name.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests;
