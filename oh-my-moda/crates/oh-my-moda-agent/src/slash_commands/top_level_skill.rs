//! 互動模式的頂層 `/<名稱>`：技能與自訂命令展開後送模型（D-102、D-320）。
//!
//! 名稱用 `Skill` 工具的同一份技能目錄解析，所以同名時的優先順序與內容都一致。
//! 只有設定 `skills.paths` 與外掛中附腳本的技能維持原本的執行方式；`.claude/skills` 的腳本不執行。

use super::{registry, SlashCommandHandler};
use crate::skill_catalog::SkillEntry;
use crate::skills::{self, SkillDefinition};
use crate::tool::skill::launch::Launch;
use crate::Agent;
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

/// 名稱對應的已登記技能，以及技能目錄中的技能或自訂命令。
fn lookup(agent: &Agent, name: &str) -> (Option<SkillDefinition>, Option<SkillEntry>) {
    let entry = (agent.skill_manager.discover && !agent.bare)
        .then(|| agent.load_skill_catalog().resolve(name).cloned())
        .flatten()
        .filter(|e| e.skill_override != SkillOverride::Off);
    (agent.skill_manager.resolve_skill(name), entry)
}

/// 使用者是否有這個名稱（不含 `/`）的技能或自訂命令。
pub fn is_user_defined(agent: &Agent, name: &str) -> bool {
    let (registered, entry) = lookup(agent, name);
    registered.is_some() || entry.is_some()
}

/// 依名稱找頂層技能；呼叫端須先持有 agent 的鎖，鎖不得跨 `await` 持有。
pub fn find(agent: &Agent, name: &str) -> Option<Found> {
    let (registered, entry) = lookup(agent, name);
    let Some(entry) = entry else { return registered.map(Found::Registered) };
    let same_dir = |d: &SkillDefinition| d.dir.canonicalize().is_ok_and(|dir| dir == entry.dir);
    match registered {
        Some(d) if entry.user_invocable && d.script_path.is_some() && same_dir(&d) => Some(Found::Registered(d)),
        _ => Some(Found::Catalog(Box::new(entry))),
    }
}

/// 技能設定 `user-invocable: false` 時，回傳要顯示給使用者的說明；不送模型。
pub fn skill_refusal(agent: &Agent, input: &str) -> Option<String> {
    refusal_of(find(agent, parse(input)?.0)?)
}

fn refusal_of(found: Found) -> Option<String> {
    match found {
        Found::Catalog(e) if !e.user_invocable => Some(format!(
            "This skill can only be invoked by Claude, not directly by users. Ask Claude to use the \"{}\" skill for you.",
            e.name
        )),
        _ => None,
    }
}

/// 同 [`SlashCommandHandler::top_level_skill_prompt`]，供沒有 handler 的 `-p` 使用。
pub async fn skill_prompt(agent: &Agent, input: &str) -> Option<SkillPrompt> {
    let (name, args) = parse(input)?;
    let found = find(agent, name)?;
    Some(expand(found, name, args).await)
}

/// 執行內嵌命令並回傳要送給模型的內容；`Err` 為中止整個技能的原因，不得送出。
pub async fn run_skill_shell(agent: &Agent, skill: &ShellSkill) -> Result<String, String> {
    agent.skill_prompt(&skill.entry, &skill.args).await
}

async fn expand(found: Found, name: &str, args: &str) -> SkillPrompt {
    match found {
        Found::Catalog(entry) => {
            let launch = Launch::new(&entry, args);
            if launch.commands().is_empty() {
                return SkillPrompt::Text(launch.literal());
            }
            return SkillPrompt::Shell(ShellSkill { entry, args: args.to_string() });
        }
        Found::Registered(definition) => {
            let args: Vec<String> = args.split_whitespace().map(String::from).collect();
            SkillPrompt::Text(match skills::execute_skill(&definition, &args).await {
                Ok(output) => output,
                Err(e) => format!("Skill '{name}' failed: {e}"),
            })
        }
    }
}

impl SlashCommandHandler {
    fn find_top_level(&self, name: &str) -> Option<Found> {
        // 鎖只在取得定義時持有，執行技能前即釋放（不跨 await）。
        let agent = self.agent.lock().expect("Failed to lock agent");
        find(&agent, name)
    }

    /// 技能設定 `user-invocable: false` 時，回傳要顯示給使用者的說明；不送模型。
    pub fn top_level_skill_refusal(&self, input: &str) -> Option<String> {
        let agent = self.agent.lock().expect("Failed to lock agent");
        skill_refusal(&agent, input)
    }

    /// `/<名稱>` 是否為頂層技能（不展開、不執行，只判斷是否存在）。
    pub fn is_top_level_skill(&self, input: &str) -> bool {
        parse(input).is_some_and(|(name, _)| {
            let agent = self.agent.lock().expect("Failed to lock agent");
            find(&agent, name).is_some()
        })
    }

    /// 頂層 `/<名稱>` 不是內建命令而是技能或自訂命令時，回傳展開後的內容，
    /// 由呼叫端當作使用者訊息送進模型。其餘情況回 `None`，交給 `handle_command`。
    pub async fn top_level_skill_prompt(&self, input: &str) -> Option<SkillPrompt> {
        let (name, args) = parse(input)?;
        // 鎖只在取得定義時持有，展開前釋放（不可跨 await）。
        let agent = self.agent.lock().expect("Failed to lock agent");
        let found = find(&agent, name)?;
        drop(agent);
        Some(expand(found, name, args).await)
    }

    /// 執行內嵌命令並回傳要送給模型的內容；`Err` 為中止整個技能的原因，不得送出。
    /// 丟棄這個 future 會停止執行中的命令。執行期間持有 agent 的鎖，與一般回合相同。
    pub async fn run_skill_shell(&self, skill: &ShellSkill) -> Result<String, String> {
        let agent = self.agent.lock().expect("Failed to lock agent");
        run_skill_shell(&agent, skill).await
    }
}
