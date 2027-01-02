//! `/skill available`（與 `/skill installed`）：列出已安裝技能，並把使用者／專案
//! 目錄的技能併入清單（D-373）。
//!
//! `SkillManager::list_installed_skills` 只掃描設定 `skills.paths` 與外掛登記的
//! 技能；此處額外把 `~/.claude/skills`（使用者）與 `.claude/skills`（專案）的
//! 技能列入 `/skill available` 的輸出：
//!
//! - 僅在 `discover = true`（`--disable-slash-commands` 與 safe mode 為 false）時附加；
//! - `bare` 模式不列（由呼叫端判斷）；
//! - `skillOverrides` 為 `Off` / `UserInvocableOnly` 者不列（`model_invocable() == false`）；
//! - 同名只列一次，使用者（`~/.claude/skills`）優先於專案；
//! - 列格式維持 `名稱 - 描述 [類型] (目錄)`，與 `list_installed_skills` 一致（SA-083.sh 依賴）；
//! - 不碰 `search_paths()`，避免讓 `/skill <名稱>`（`find_skill` → `search_paths()`）執行
//!   這兩個目錄的腳本（參見 `top_level_skill.rs` 的警告）。

use crate::skill_catalog::{SkillCatalog, SkillRoots, SkillSource};
use crate::skills;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::SkillManager;

impl SkillManager {
    /// 回傳 `/skill available` 該列出的技能：`search_paths()` 結果（設定路徑＋外掛）額外
    /// 併入使用者與專案目錄的技能。
    ///
    /// `discover` 為 `false` 時不附加目錄來源；`bare` 與 `skillOverrides: off` 之過濾
    /// 由呼叫端在 `handle_skill_subcommand` 依 `agent.bare` 與 `agent.settings.skill_overrides`
    /// 決定後傳入。
    pub fn available_skills(
        &self,
        home: Option<&Path>,
        cwd: &Path,
        skill_overrides: &oh_my_moda_config::settings::SkillOverrides,
    ) -> (Vec<crate::skills::SkillDefinition>, Vec<String>) {
        let (mut installed, mut warnings) = self.list_installed_skills();
        if !self.discover {
            return (installed, warnings);
        }

        let roots = SkillRoots {
            home: home.map(Path::to_path_buf),
            cwd: cwd.to_path_buf(),
            configured: self
                .config
                .paths
                .iter()
                .map(PathBuf::from)
                .collect(),
            plugins: Vec::new(),
            variables: Vec::new(),
        };
        let catalog = SkillCatalog::load(&roots, skill_overrides);

        let mut names: HashSet<String> = installed.iter().map(|s| s.name.clone()).collect();
        for entry in catalog.entries() {
            if !matches!(
                entry.source,
                SkillSource::User | SkillSource::Project
            ) || !entry.skill_override.model_invocable()
            {
                continue;
            }
            if names.contains(&entry.name) {
                continue;
            }
            match skills::load_skill_from_dir(&entry.dir) {
                Ok(skill) => {
                    names.insert(skill.name.clone());
                    installed.push(skill);
                }
                Err(e) => warnings.push(format!("{}: {e}", entry.dir.display())),
            }
        }

        installed.sort_by(|a, b| a.name.cmp(&b.name));
        (installed, warnings)
    }
}
