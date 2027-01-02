//! D-052：session 啟動時依 scope 載入 MCP 伺服器（對齊 Claude Code）。
//!
//! | scope   | 位置（D-053）                                  |
//! |---------|------------------------------------------------|
//! | local   | `~/.ommd.json` 的 `projects.<cwd>.mcpServers`  |
//! | project | `<cwd>/.mcp.json`                              |
//! | user    | `~/.claude.json`（頂層 mcpServers；舊檔 ~/.claude/mcp.json 僅讀相容）|
//!
//! - 同名伺服器優先序：local > project > user；`--mcp-config` 的同名條目再覆蓋 scope。
//! - `--strict-mcp-config`：不載入任何 scope（由呼叫端略過本模組）。
//! - `deniedMcpServers`（REQ-115）對所有 scope 生效；被隱藏者不詢問核准。
//! - 專案 `.mcp.json`：依 `disabledMcpjsonServers` > `enableAllProjectMcpServers`／
//!   `enabledMcpjsonServers` 決定；都沒有時互動模式詢問並把選擇寫進 `~/.ommd.json` 的
//!   `projects.<cwd>`（`user_choices`），非互動模式不詢問、不載入，stderr 印一行提示。
//! - D-137：專案內的設定檔只能拒絕、不能核准；被忽略的核准在 stderr 印一行。
//! - D-086：`.mcp.json` 條目上的 `approved`／`rejected` 一律忽略（進版控的檔不得自帶核准）。

use super::config::{load_scope, local_store, scope_location, McpServerConfig, Scope, OLD_FILE_LABEL};
use oh_my_moda_agent::tool::mcp::{McpRefusals, RefusalReason};
use oh_my_moda_config::denied_mcp::DeniedMcpServers;
use oh_my_moda_config::mcp::{McpConfig, McpServer, McpServerEntry};
use oh_my_moda_config::mcp_expand::server_vars;
use oh_my_moda_config::mcp_source::McpSource;
use oh_my_moda_config::mcpjson_choices::{McpjsonChoices, SettingsVerdict};
use std::collections::BTreeMap;
use std::path::Path;

mod approval_prompt;
pub(crate) mod local_choices;
pub(crate) mod user_choices;

/// 未核准的 `.mcp.json` 伺服器如何處理。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingPolicy {
    /// 互動 session：逐一詢問並寫回選擇。
    Ask,
    /// 非互動：不詢問、不載入；`notice` 為 true 時 stderr 印一行提示（`-p` session）。
    Skip { notice: bool },
}

/// 專案伺服器的核准判定（純函式）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProjectDecision {
    Load,
    Reject,
    Pending,
}

/// 互動詢問的回答。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    /// 使用此伺服器（加進 `~/.ommd.json` 的 `enabledMcpjsonServers`）。
    Approve,
    /// 使用本專案所有 `.mcp.json` 伺服器（其餘待核准者一併核准）。
    ApproveAll,
    /// 不使用此伺服器（加進 `~/.ommd.json` 的 `disabledMcpjsonServers`）。
    Reject,
}

/// 只看設定層（D-086：不讀 `.mcp.json` 條目上的 `approved`／`rejected`）。
pub(crate) fn project_decision(name: &str, choices: &McpjsonChoices) -> ProjectDecision {
    match choices.verdict(name) {
        SettingsVerdict::Disabled => ProjectDecision::Reject,
        SettingsVerdict::Enabled => ProjectDecision::Load,
        SettingsVerdict::Unset => ProjectDecision::Pending,
    }
}

/// 解析互動回答；空白或其他輸入＝不使用（fail-closed）。
pub(crate) fn parse_answer(input: &str) -> Answer {
    match input.trim().to_ascii_lowercase().as_str() {
        "y" | "yes" => Answer::Approve,
        "a" | "all" => Answer::ApproveAll,
        _ => Answer::Reject,
    }
}

/// session 入口：讀取目前目錄、設定層，未核准者依 `policy` 處理（互動詢問走 stdin）。
pub(crate) fn load_for_session(policy: PendingPolicy, denied: &DeniedMcpServers) -> (McpConfig, McpRefusals) {
    let Ok(cwd) = std::env::current_dir() else {
        return (McpConfig::empty(), McpRefusals::new());
    };
    let choices = user_choices::load(&cwd);
    load_scoped(&cwd, denied, &choices, policy, &mut approval_prompt::ask)
}

/// 依 scope 載入並合併（`ask` 回 None＝沒有回答：本次不載入、不寫回）。
/// 回傳可載入的允許清單，以及已設定但被拒絕載入的伺服器與原因（D-080）。
pub(crate) fn load_scoped(
    cwd: &Path,
    denied: &DeniedMcpServers,
    choices: &McpjsonChoices,
    policy: PendingPolicy,
    ask: &mut dyn FnMut(&str, &McpServerConfig) -> Option<Answer>,
) -> (McpConfig, McpRefusals) {
    let notice = policy != PendingPolicy::Skip { notice: false };
    let read = |scope: Scope| match load_scope(scope, cwd) {
        Ok(servers) => servers,
        Err(e) => {
            if notice {
                eprintln!("[mcp] 略過 {} scope 的 MCP 設定：{:#}", scope.as_str(), e);
            }
            BTreeMap::new()
        }
    };
    let (user, project, local) = (read(Scope::User), read(Scope::Project), read(Scope::Local));
    // 展開只在記憶體內進行，供政策比對；核准畫面只用原文，核准之後才會啟動。
    let vars = server_vars();
    let visible = |name: &str, cfg: &McpServerConfig| !denied.hide_and_log(name, &cfg.raw().expand(&vars));
    let considered = |name: &str, cfg: &McpServerConfig| !local.contains_key(name) && visible(name, cfg);
    if notice {
        user_choices::print_ignored_notice(choices, project.iter().filter(|(n, c)| considered(n, c)).map(|(n, _)| n));
    }
    if policy == PendingPolicy::Ask {
        let pending = |n: &str, c: &McpServerConfig| {
            project_decision(n, choices) == ProjectDecision::Pending && considered(n, c)
        };
        approval_prompt::show_all(project.iter().filter(|(n, c)| pending(n, c)));
    }
    let state = local_store::state_path();
    // 傳回的 project 已過濾：僅留下核准載入者；被拒絕／停用／未核准者記在 refusals。
    let (project, mut refusals, skipped) =
        approve_project(&state, cwd, project, choices, policy, ask, considered, &local);
    // 非互動跳過的未核准專案伺服器：補記為 Unapproved，並保留既有的 stderr 提示。
    for name in &skipped {
        refusals.insert(name.clone(), RefusalReason::Unapproved);
    }
    let mut servers = BTreeMap::new();
    let scoped = |scope, servers: BTreeMap<_, _>| servers.into_iter().map(move |(name, cfg)| (scope, name, cfg));
    for (scope, name, cfg) in
        scoped(Scope::User, user).chain(scoped(Scope::Project, project)).chain(scoped(Scope::Local, local))
    {
        let Some(entry) = to_entry(&cfg) else { continue };
        let origin = if cfg.from_old_file { OLD_FILE_LABEL.to_string() } else { scope_location(scope, cwd) };
        // 政策比對與連線使用同一份展開結果（REQ-299 FR-299-06）。
        let source = match scope {
            Scope::User => McpSource::User,
            Scope::Project => McpSource::Project,
            Scope::Local => McpSource::Local,
        };
        let server = McpServer::new(&name, entry, &vars, origin, source);
        if denied.hide_and_log(&name, server.expanded()) {
            // user / local 伺服器被 deniedMcpServers 隱藏（專案伺服器已由 approve_project 記錄）
            refusals.insert(name.to_string(), RefusalReason::Denied);
            servers.remove(&name);
            continue;
        }
        servers.insert(name, server);
    }
    (McpConfig { servers }, refusals)
}

/// 回傳可載入的專案伺服器，以及被拒絕載入的專案伺服器與原因（D-080）。
/// `considered` 為 false 者（被 local 覆蓋或被拒絕政策隱藏）不詢問、不回傳。
fn approve_project(
    state: &Path,
    cwd: &Path,
    project: BTreeMap<String, McpServerConfig>,
    choices: &McpjsonChoices,
    policy: PendingPolicy,
    ask: &mut dyn FnMut(&str, &McpServerConfig) -> Option<Answer>,
    considered: impl Fn(&str, &McpServerConfig) -> bool,
    local: &BTreeMap<String, McpServerConfig>,
) -> (BTreeMap<String, McpServerConfig>, McpRefusals, Vec<String>) {
    let mut loaded = BTreeMap::new();
    let mut skipped = Vec::new();
    let mut refusals = McpRefusals::new();
    let (mut enabled, mut disabled) = (Vec::new(), Vec::new());
    let mut approve_all = false;
    for (name, cfg) in &project {
        if !considered(name, cfg) {
            // `considered` 為 false 時：被 `local` 覆蓋（不記錄，local 版本會載入），
            // 或被 `deniedMcpServers` 隱藏（記錄 Denied）。
            if !local.contains_key(name) {
                refusals.insert(name.clone(), RefusalReason::Denied);
            }
            continue;
        }
        let load = match project_decision(name, choices) {
            ProjectDecision::Load => true,
            ProjectDecision::Reject => {
                refusals.insert(name.clone(), RefusalReason::Disabled);
                false
            }
            ProjectDecision::Pending => match policy {
                PendingPolicy::Skip { .. } => {
                    skipped.push(name.clone());
                    false
                }
                PendingPolicy::Ask => {
                    let answer = if approve_all { Some(Answer::ApproveAll) } else { ask(name, cfg) };
                    approve_all |= answer == Some(Answer::ApproveAll);
                    match answer {
                        Some(Answer::Approve | Answer::ApproveAll) => {
                            enabled.push(name.clone());
                            true
                        }
                        Some(Answer::Reject) => {
                            refusals.insert(name.clone(), RefusalReason::Disabled);
                            disabled.push(name.clone());
                            false
                        }
                        None => {
                            refusals.insert(name.clone(), RefusalReason::Unapproved);
                            false
                        }
                    }
                }
            },
        };
        if load {
            loaded.insert(name.clone(), cfg.clone());
        }
    }
    if let Err(e) = user_choices::record(state, cwd, &enabled, &disabled) {
        eprintln!("[mcp] 無法寫入 .mcp.json 核准選擇（{}）：{:#}", state.display(), e);
    }
    if policy == (PendingPolicy::Skip { notice: true }) && !skipped.is_empty() {
        eprintln!(
            "[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：{}；{}",
            skipped.join(", "),
            user_choices::HOW_TO_APPROVE
        );
    }
    (loaded, refusals, skipped)
}

pub(crate) fn to_entry(cfg: &McpServerConfig) -> Option<McpServerEntry> {
    if cfg.command.is_none() && cfg.url.is_none() {
        return None;
    }
    Some(McpServerEntry {
        kind: Some(cfg.transport.clone()),
        legacy_kind: None,
        command: cfg.command.clone(),
        args: cfg.args.clone(),
        env: cfg.env.clone(),
        url: cfg.url.clone(),
        headers: cfg.headers.clone(),
        headers_helper: cfg.headers_helper.clone(),
        allowed_commands: Vec::new(),
        timeout: cfg.timeout.clone(),
    })
}

/// 合併 scope 與 `--mcp-config`：旗標檔的同名條目覆蓋 scope。
pub(crate) fn merge_flag(mut scoped: McpConfig, flag: McpConfig) -> McpConfig {
    scoped.servers.extend(flag.servers);
    scoped
}

#[cfg(test)]
mod tests;
