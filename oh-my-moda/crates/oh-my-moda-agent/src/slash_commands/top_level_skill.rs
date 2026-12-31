//! 互動模式的頂層 `/<名稱>`：技能與自訂命令展開後送模型（D-102、D-320）。
//!
//! 名稱用 `Skill` 工具的同一份技能目錄解析，所以同名時的優先順序與內容都一致。
//! 目錄中找不到、但已登記的技能（`skills.paths`、外掛、`/skill load`）走相同的展開流程。
//! 叫用技能不執行目錄中的任何腳本（D-413）。

use super::{registry, SkillManager, SlashCommandHandler};
use crate::skill_catalog::{entry_at, SkillEntry, SkillSource};
use crate::skills::{self, SkillDefinition};
use crate::tool::skill::launch::Launch;
use crate::Agent;
use oh_my_moda_config::printable::printable;
use oh_my_moda_config::settings::SkillOverride;

struct Found {
    entry: Box<SkillEntry>,
    /// 內嵌命令是否照一般流程執行；否則保留原文。
    run_commands: bool,
    /// 來自 `skills.paths`、外掛或 `/skill load`：目錄中的 `run.sh` 以前叫用時會執行。
    implicit_script: bool,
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
fn find(agent: &Agent, name: &str) -> Option<Found> {
    let (registered, entry) = lookup(agent, name);
    if let Some(entry) = entry {
        let registered = registered.is_some_and(|d| d.dir.canonicalize().is_ok_and(|dir| dir == entry.dir));
        let implicit_script = registered || entry.source == SkillSource::Plugin;
        return Some(Found { entry: Box::new(entry), run_commands: true, implicit_script });
    }
    registered_found(agent, &registered?)
}

fn registered_found(agent: &Agent, definition: &SkillDefinition) -> Option<Found> {
    let manager = &agent.skill_manager;
    let mut entry = match manager.registered_entry(definition) {
        Ok(entry) => entry,
        Err(e) => {
            oh_my_moda_config::terminal_output::print(|| eprintln!("warning: skill {}: {e}", definition.name));
            return None;
        }
    };
    entry.variables.extend(agent.skill_variables(&crate::exec_cwd::current().unwrap_or_default()));
    let off = agent.settings.skill_overrides.get(&definition.name) == Some(&SkillOverride::Off);
    let run_commands = !agent.bare && !off && manager.runs_inline(&definition.name);
    Some(Found { entry: Box::new(entry), run_commands, implicit_script: true })
}

impl SkillManager {
    fn registered_entry(&self, definition: &SkillDefinition) -> anyhow::Result<SkillEntry> {
        let plugin = self.plugin_skills.iter().any(|s| s.dir == definition.dir);
        // 來源不明的目錄比照專案技能：資料夾未受信任時不執行內嵌命令。
        let source = if plugin { SkillSource::Plugin } else { SkillSource::Project };
        entry_at(&definition.dir, &definition.name, source)
    }

    /// 停用技能功能的模式不執行內嵌命令；`auto_load` 關閉時只限明確載入的技能。
    fn runs_inline(&self, name: &str) -> bool {
        self.discover && (self.config.auto_load || self.loaded_skills.contains_key(name))
    }

    /// `/skill <名稱>`：只顯示內文，不送模型，也不執行任何命令。
    pub(super) fn show_skill(&self, name: &str, args: &str) -> String {
        let loaded = self.loaded_skills.get(name).map(|l| l.definition.clone());
        let definition = match loaded.map_or_else(|| self.find_skill(name), Ok) {
            Ok(definition) => definition,
            Err(e) => return format!("Failed to load skill '{name}': {e}"),
        };
        match self.registered_entry(&definition) {
            Ok(entry) => {
                warn_ignored(&entry, true);
                Launch::new(&entry, args).literal()
            }
            Err(e) => format!("Failed to load skill '{name}': {e}"),
        }
    }
}

/// 使用者叫用附腳本的技能時提示一次。
fn warn_ignored(entry: &SkillEntry, implicit_script: bool) {
    // 命令檔的 `dir` 是整個命令目錄
    if entry.source == SkillSource::Command {
        return;
    }
    let (script, timeout) = skills::ignored_script_fields(&entry.dir, implicit_script, &entry.body);
    let timeout = timeout.then_some("欄位 timeout_secs 已忽略");
    let message = match script {
        Some(script) => {
            let script = printable(&script);
            let shell = if script.ends_with(".sh") { "bash " } else { "" };
            let note = timeout.map(|t| format!("；{t}")).unwrap_or_default();
            format!("{script} 不再自動執行；要執行請在內文寫 !`{shell}${{CLAUDE_SKILL_DIR}}/{script}`{note}")
        }
        None => match timeout {
            Some(timeout) => timeout.to_string(),
            None => return,
        },
    };
    let name = printable(&entry.name);
    oh_my_moda_config::terminal_output::print(|| eprintln!("warning: 技能 {name}：{message}"));
}

/// 技能設定 `user-invocable: false` 時，回傳要顯示給使用者的說明；不送模型。
pub fn skill_refusal(agent: &Agent, input: &str) -> Option<String> {
    refusal_of(find(agent, parse(input)?.0)?)
}

fn refusal_of(found: Found) -> Option<String> {
    let name = &found.entry.name;
    (!found.entry.user_invocable).then(|| {
        format!("This skill can only be invoked by Claude, not directly by users. Ask Claude to use the \"{name}\" skill for you.")
    })
}

/// 同 [`SlashCommandHandler::top_level_skill_prompt`]，供沒有 handler 的 `-p` 使用。
pub async fn skill_prompt(agent: &Agent, input: &str) -> Option<SkillPrompt> {
    let (name, args) = parse(input)?;
    let found = find(agent, name)?;
    Some(expand(found, args))
}

/// 執行內嵌命令並回傳要送給模型的內容；`Err` 為中止整個技能的原因，不得送出。
pub async fn run_skill_shell(agent: &Agent, skill: &ShellSkill) -> Result<String, String> {
    agent.skill_prompt(&skill.entry, &skill.args).await
}

fn expand(found: Found, args: &str) -> SkillPrompt {
    warn_ignored(&found.entry, found.implicit_script);
    let launch = Launch::new(&found.entry, args);
    if !found.run_commands || launch.commands().is_empty() {
        return SkillPrompt::Text(launch.literal());
    }
    SkillPrompt::Shell(ShellSkill { entry: found.entry, args: args.to_string() })
}

impl SlashCommandHandler {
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
        Some(expand(found, args))
    }

    /// 執行內嵌命令並回傳要送給模型的內容；`Err` 為中止整個技能的原因，不得送出。
    /// 丟棄這個 future 會停止執行中的命令。執行期間持有 agent 的鎖，與一般回合相同。
    pub async fn run_skill_shell(&self, skill: &ShellSkill) -> Result<String, String> {
        let agent = self.agent.lock().expect("Failed to lock agent");
        run_skill_shell(&agent, skill).await
    }
}
