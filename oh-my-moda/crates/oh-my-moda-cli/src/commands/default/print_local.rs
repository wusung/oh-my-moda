//! `-p` 在本機回答、不送模型的斜線指令（REQ-296 FR-296-02）：
//! `/usage` `/cost` `/stats` `/debug` `/output-style` `/autocompact` `/recap`
//! `/goal`（無參數）、`/clear` `/new` `/reset`。
//!
//! 判定用原文（`registry::from_prompt`，不去空白）：`"  /usage"` 是一般訊息，會送給模型；
//! 多餘參數或換行不影響判定（`/cost extra` 與 `/cost` 相同）。

use super::{print_debug, print_output_style};
use crate::commands::{autocompact, recap, usage};
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_agent::context_command;
use oh_my_moda_agent::goal;
use oh_my_moda_agent::slash_commands::mcp;
use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_config::permission_rules::{permission_add_remove, RuleList, writable_settings_path};
use serde_json::Value;
use std::io::Write;
use uuid::Uuid;

/// `text`：給使用者看的文字，失敗的說明也放這裡。`name`：不含 `/` 的指令名稱。
pub(super) struct Answer {
    pub text: String,
    pub name: &'static str,
    /// 真時表示操作失敗，訊息寫入 stderr（如符號連結拒寫）；否則寫 stdout。
    pub err: bool,
}

/// 本機回答的斜線指令。不是本機指令（或 `/goal <條件>`）時回傳 `None`。
pub(super) async fn answer(prompt: &str, agent: &Agent, session: Option<Uuid>) -> Option<Answer> {
    let command = registry::from_prompt(prompt)?;
    if command.print != PrintKind::Local && command.print != PrintKind::LocalSession {
        return None;
    }
    let text = match command.name {
        "/context" => {
            let all = prompt.split_whitespace().nth(1) == Some("all");
            // 互動模式的版面含顏色控制碼；`-p` 的輸出給腳本讀，一律去掉。
            strip_terminal_controls(&context_command::agent_context_output(agent, all))
        }
        "/mcp" => mcp::handle(agent),
        "/usage" | "/cost" | "/stats" => {
            let window = usage::parse_slash(prompt);
            usage::report(session, &agent.settings.model_name(), window).await
        }
        "/debug" => print_debug::answer(command.name)?,
        "/output-style" => match print_output_style::answer(prompt, agent)? {
            Ok(text) => text,
            Err(reason) => reason,
        },
        "/autocompact" => {
            let path = writable_settings_path();
            let rest = prompt[command.name.len()..].trim();
            let value = if rest.is_empty() { None } else { Some(rest) };
            match autocompact::run_with_path(&path, value.as_deref()) {
                Ok(text) => text,
                Err(reason) => reason,
            }
        }
        "/recap" => {
            let store = SessionStore::with_default_dir();
            match session {
                Some(id) => recap::generate_summary_for_session(&store, &id),
                None => "尚無可摘要的會話。".to_string(),
            }
        }
        "/goal" => {
            let rest = prompt[command.name.len()..].trim();
            if rest.is_empty() {
                goal::goal_show_text(&agent.goal)
            } else {
                return None;
            }
        }
        "/clear" | "/new" | "/reset" => String::new(),
        "/permissions" => {
            let rest = prompt[command.name.len()..].trim();
            let mut words = rest.split_whitespace();
            let adding = match words.next() {
                Some("add") => true,
                Some("remove") => false,
                _ => {
                    return Some(Answer {
                        text: "用法：/permissions add|remove <allow|deny> <rule>\n例：/permissions add allow Read(*)".to_string(),
                        name: &command.name[1..],
                        err: false,
                    })
                }
            };
            let list = match words.next() {
                Some("allow") => RuleList::Allow,
                Some("deny") => RuleList::Deny,
                Some("ask") => RuleList::Ask,
                _ => {
                    return Some(Answer {
                        text: "用法：/permissions add|remove <allow|deny> <rule>\n例：/permissions add allow Read(*)".to_string(),
                        name: &command.name[1..],
                        err: false,
                    })
                }
            };
            let rule: String = words.collect::<Vec<_>>().join(" ");
            let rule = rule.trim();
            if rule.is_empty() {
                return Some(Answer {
                    text: "請提供規則，例：/permissions add allow Read(*)".to_string(),
                    name: &command.name[1..],
                    err: false,
                });
            }
            match permission_add_remove(adding, list, rule) {
                Ok(text) => Answer {
                    text,
                    name: &command.name[1..],
                    err: false,
                },
                Err(text) => Answer {
                    text,
                    name: &command.name[1..],
                    err: true,
                },
            }
        }
        _ => return None,
    };
    Some(Answer { text, name: &command.name[1..] })
}

/// 印出本機回答並結束行程（結束碼 0）：命中則輸出並 `exit(0)`，否則直接返回。
/// `text` 結尾恰好一個換行；`json`/`stream-json` 補 `local_command` 並 `is_error: false`。
pub(super) async fn handle(
    prompt: &str,
    output_format: &str,
    disabled: bool,
    agent: &Agent,
    session: Option<Uuid>,
    make_result: &dyn Fn(bool, &str, &str) -> Value,
) {
    if disabled {
        return;
    }
    let Some(answer) = answer(prompt, agent, session).await else { return };
    match output_format {
        "json" | "stream-json" => {
            let mut result = make_result(false, "success", answer.text.trim_end());
            result
                .as_object_mut()
                .unwrap()
                .insert("local_command".to_string(), Value::String(answer.name.into()));
            println!("{}", result);
        }
        _ => {
            if answer.err {
                eprintln!("{}", answer.text);
            } else {
                print!("{}", answer.text);
                if !answer.text.ends_with('\n') {
                    println!();
                }
            }
        }
    }
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    std::process::exit(0);
}
