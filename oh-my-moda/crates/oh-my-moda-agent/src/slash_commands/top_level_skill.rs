//! 互動模式的頂層 `/<名稱>`：技能與自訂命令展開後送模型（D-102、D-320）。
//!
//! 名稱用 `Skill` 工具的同一份技能目錄解析，所以同名時的優先順序與內容都一致。
//! 只有設定 `skills.paths` 與外掛中附腳本的技能維持原本的執行方式；`.claude/skills` 的腳本不執行。

use super::{registry, SlashCommandHandler};
use crate::Agent;
use crate::skill_catalog::SkillEntry;
use crate::skills::{self, SkillDefinition};
use crate::tool::skill::launch::Launch;
use oh_my_moda_config::settings::SkillOverride;

enum Found {
    Catalog(Box<SkillEntry>),
    /// 已載入、`skills.paths` 或外掛登記的技能。
    Registered(SkillDefinition),
}

/// 頂層 `/<名稱>` 展開的結果。
pub enum SkillPrompt {
    /// 可以直接送給模型。
    Text(String),
    /// 內文有內嵌命令，要先以 [`SlashCommandHandler::run_skill_shell`] 執行。
    Shell(ShellSkill),
}

/// 等待執行內嵌命令的技能。
pub struct ShellSkill {
    entry: Box<SkillEntry>,
    args: String,
}

/// `/<名稱> <參數>` 的名稱與參數；不是斜線開頭，或是內建命令時為 `None`。
fn parse(input: &str) -> Option<(&str, &str)> {
    let input = input.trim();
    let (command, args) = input.split_once(char::is_whitespace).unwrap_or((input, ""));
    let name = command.strip_prefix('/').filter(|n| !n.is_empty())?;
    registry::find(command).is_none().then_some((name, args.trim()))
}

/// 判斷名稱是否有可供頂層 `/<名稱>` 使用的使用者定義項目（技能或自訂命令）。
/// 與 [`SlashCommandHandler::find_top_level`] 共用同一份查找邏輯，不另寫一套。
fn has_user_defined(agent: &Agent, name: &str) -> bool {
    let registered = agent.skill_manager.resolve_skill(name).is_some();
    let entry = (agent.skill_manager.discover && !agent.bare)
        .then(|| agent.load_skill_catalog().resolve(name).cloned())
        .flatten()
        .filter(|e| e.skill_override != SkillOverride::Off);
    registered || entry.is_some()
}

/// 頂層 `/<名稱>` 是否為使用者定義的技能或自訂命令（`name` 不含 `/`）。
/// 判斷與 [`find_top_level`] 相同：`skill_manager.resolve_skill` 找得到，
/// 或（`discover` 而且不是 `bare`）技能目錄找得到，而且 `skill_override` 不是 `Off`。
pub fn is_user_defined(agent: &Agent, name: &str) -> bool {
    has_user_defined(agent, name)
}

impl SlashCommandHandler {
    fn find_top_level(&self, name: &str) -> Option<Found> {
        // 鎖只在取得定義時持有，執行技能前即釋放（不跨 await）。
        let agent = self.agent.lock().expect("Failed to lock agent");
        let registered = agent.skill_manager.resolve_skill(name);
        let entry = (agent.skill_manager.discover && !agent.bare)
            .then(|| agent.load_skill_catalog().resolve(name).cloned())
            .flatten()
            .filter(|e| e.skill_override != SkillOverride::Off);
        let Some(entry) = entry else { return registered.map(Found::Registered) };
        let same_dir = |d: &SkillDefinition| d.dir.canonicalize().is_ok_and(|dir| dir == entry.dir);
        match registered {
            Some(d) if entry.user_invocable && d.script_path.is_some() && same_dir(&d) => Some(Found::Registered(d)),
            _ => Some(Found::Catalog(Box::new(entry))),
        }
    }

    /// 技能設定 `user-invocable: false` 時，回傳要顯示給使用者的說明；不送模型。
    pub fn top_level_skill_refusal(&self, input: &str) -> Option<String> {
        match self.find_top_level(parse(input)?.0)? {
            Found::Catalog(e) if !e.user_invocable => Some(format!(
                "This skill can only be invoked by Claude, not directly by users. Ask Claude to use the \"{}\" skill for you.",
                e.name
            )),
            _ => None,
        }
    }

    /// 頂層 `/<名稱>` 不是內建命令而是技能或自訂命令時，回傳展開後的內容，
    /// 由呼叫端當作使用者訊息送進模型。其餘情況回 `None`，交給 `handle_command`。
    pub async fn top_level_skill_prompt(&self, input: &str) -> Option<SkillPrompt> {
        let (name, args) = parse(input)?;
        let definition = match self.find_top_level(name)? {
            Found::Catalog(entry) => {
                let launch = Launch::new(&entry, args);
                if launch.commands().is_empty() {
                    return Some(SkillPrompt::Text(launch.literal()));
                }
                return Some(SkillPrompt::Shell(ShellSkill { entry, args: args.to_string() }));
            }
            Found::Registered(definition) => definition,
        };
        let args: Vec<String> = args.split_whitespace().map(String::from).collect();
        Some(SkillPrompt::Text(match skills::execute_skill(&definition, &args).await {
            Ok(output) => output,
            Err(e) => format!("Skill '{name}' failed: {e}"),
        }))
    }

    /// 執行內嵌命令並回傳要送給模型的內容；`Err` 為中止整個技能的原因，不得送出。
    /// 丟棄這個 future 會停止執行中的命令。執行期間持有 agent 的鎖，與一般回合相同。
    pub async fn run_skill_shell(&self, skill: &ShellSkill) -> Result<String, String> {
        let agent = self.agent.lock().expect("Failed to lock agent");
        agent.skill_prompt(&skill.entry, &skill.args).await
    }
}
