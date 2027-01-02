//! D-124：互動會話切換的唯一路徑（`/clear`、`/reset`、`/new`、`/resume`、`/teleport`）。
//!
//! 所有每會話狀態都在 [`Switch::switch_to`] 一次換掉；新增每會話狀態時加在那裡，
//! 不要在各指令內各自更新。語意對齊 Claude Code：`/clear` 以空的上下文開始新會話，
//! 舊會話保留可續接；`/clear <name>` 為舊會話命名，不帶參數則新會話沿用原名稱。

use super::auto_recap::AutoRecap;
use super::{goal_command, goal_loop, network_consent, queued, replay, session_start, submission};
use crate::args::validate_session_name;
use crate::session_helpers::{attach_history, persist_session_agent, persist_session_name, pick_session_interactive};
use oh_my_moda_agent::cli_session_store::{SessionError, SessionStore};
use oh_my_moda_agent::slash_commands::{SlashCommandHandler, CLEAR_SCREEN};
use oh_my_moda_agent::background::detach_main;
use oh_my_moda_agent::tool::mcp::SUBSCRIPTIONS;
use oh_my_moda_agent::tool::worktree_access::state;
use oh_my_moda_agent::Agent;
use oh_my_moda_cli::prompt_hook::Notice;
use oh_my_moda_cli::turn_interrupt::{self, TurnInterruptConfig};
use oh_my_moda_cli::{bottom_bar, render, session_end, turn_status};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// 目前會話；`id` 為 `None` 表示不持久化。
pub(crate) struct Current {
    pub(crate) id: Option<Uuid>,
    pub(crate) name: Option<String>,
    /// 啟動時接續的會話已有的名稱（沒有給 `--name`）；只用於上分隔線（D-195）。
    resumed_name: Option<String>,
}

impl Current {
    pub(crate) fn at_startup(id: Option<Uuid>, name: Option<String>) -> Self {
        let resumed_name = if name.is_none() { id.as_ref().and_then(stored_name) } else { None };
        // 第一個輸入就是 `/goal` 時，回合中的 `/status` 與 `ommd stop` 也要有會話 ID。
        goal_loop::set_session(id);
        Self { id, name, resumed_name }
    }

    /// 上分隔線顯示的名稱（FR-207-15）。hook 以 `sessionTitle` 改過名稱時，先更新狀態列與終端標題。
    pub(crate) fn shown_name(&mut self) -> Option<&str> {
        if let Some(name) = self.id.and_then(|id| oh_my_moda_cli::prompt_hook::take_renamed(&id.to_string())) {
            oh_my_moda_cli::statusline::rename(&name);
            show_title(&name);
            self.name = Some(name);
        }
        self.name.as_deref().or(self.resumed_name.as_deref())
    }
}

/// 更新終端標題。
fn show_title(name: &str) {
    if oh_my_moda_cli::render::interactive() {
        oh_my_moda_cli::terminal_title::set(name);
    }
}

/// 切換會話時要一併更新的對象。
pub(crate) struct Switch<'a> {
    pub(crate) agent: &'a Arc<Mutex<Agent>>,
    pub(crate) handler: &'a mut SlashCommandHandler,
    pub(crate) recap: &'a mut AutoRecap,
    pub(crate) current: &'a mut Current,
    pub(crate) no_persistence: bool,
}

/// 處理會切換會話的指令；不是這類指令時回傳 `false`。
pub(crate) async fn command(input: &str, ctx: &mut Switch<'_>) -> bool {
    let (head, rest) = input.split_once(char::is_whitespace).unwrap_or((input, ""));
    match (head, rest.trim()) {
        ("/clear" | "/reset" | "/new", name) => ctx.clear(name).await,
        ("/resume", name) => ctx.resume(name).await,
        // SA-053 / REQ-053-04：`/teleport` 返回原會話或切換至指定會話。
        ("/teleport", "") => super::handle_teleport_return(ctx).await,
        ("/teleport", target) => super::handle_teleport_to(ctx, target).await,
        _ => return false,
    }
    true
}

/// 會話剛開始：顯示先前的對話（SA-335），設定排隊訊息的檢查，執行 `SessionStart` hook
/// 並登記 `SessionEnd` hook（SA-346）。
pub(crate) fn opened(agent: &Arc<Mutex<Agent>>, id: Option<Uuid>, forked: bool) {
    replay::show(agent);
    oh_my_moda_cli::resume_hint::current(id);
    queued::install_checks(agent, id);
    let agent = agent.lock().unwrap_or_else(|e| e.into_inner());
    session_start::begin(&agent, id, if forked { "fork" } else { agent.session_start_source() });
    session_end::begin(&agent, turn_interrupt::session_key(id));
}

impl Switch<'_> {
    /// 換到既有的會話 `id`，worktree 狀態改用該會話自己的。呼叫前須確認會話已存在。
    pub(super) async fn activate(&mut self, id: Option<Uuid>) {
        // `/teleport` 指到目前的會話時，會話沒有結束。
        if self.current.id != id {
            self.end("resume").await;
        }
        self.switch_to(id, state::bind);
        self.run_session_start(id, "resume");
    }

    fn run_session_start(&self, id: Option<Uuid>, source: &'static str) {
        let agent = self.agent.lock().unwrap_or_else(|e| e.into_inner());
        session_start::begin(&agent, id, source);
        session_end::begin(&agent, turn_interrupt::session_key(id));
    }

    /// 執行目前會話的 `SessionEnd` hook；須在換到新會話之前呼叫。Esc 只終止 hook，切換照常進行。
    async fn end(&self, reason: &'static str) {
        if !session_end::pending() {
            return;
        }
        turn_status::begin();
        let cfg = TurnInterruptConfig::for_session(turn_interrupt::session_key(self.current.id), render::interactive());
        let _bar = if cfg.watch_keyboard { bottom_bar::begin_turn() } else { None };
        for message in session_end::finish(reason, &cfg).await {
            submission::show(Notice::Failure(message));
        }
    }

    /// 換到 `id`（`None`＝不持久化的空對話）；`switch_worktree` 見 [`attach_history`]。
    fn switch_to(&mut self, id: Option<Uuid>, switch_worktree: fn(Option<Uuid>) -> Option<String>) {
        let name = match &id {
            Some(id) => stored_name(id),
            None => self.current.name.clone(),
        };
        {
            let mut agent = self.agent.lock().unwrap_or_else(|e| e.into_inner());
            agent.unbind_session();
            if let Some(id) = &id {
                agent.init_scratchpad(id);
            }
            attach_history(&mut agent, id, false, switch_worktree);
        }
        self.handler.set_session(id);
        self.handler.background_reviews.detach();
        detach_main();
        SUBSCRIPTIONS.stop_all();
        *self.recap = AutoRecap::new();
        goal_loop::set_session(id);
        goal_loop::forget_deferred();
        network_consent::forget_session(self.agent);
        oh_my_moda_cli::statusline::switch_session(id, name.clone());
        if name != self.current.name {
            show_title(name.as_deref().unwrap_or("ommd"));
        }
        *self.current = Current { id, name, resumed_name: None };
        oh_my_moda_cli::resume_hint::current(id);
        queued::install_checks(self.agent, id); // SA-346：之後排入的訊息用新會話的 hook 檢查
    }

    async fn clear(&mut self, old_name: &str) {
        if !old_name.is_empty() {
            if let Err(e) = validate_session_name(old_name) {
                eprintln!("Error: {}", e.replacen("--name", "session name", 1));
                return;
            }
        }
        let id = if self.no_persistence {
            if !old_name.is_empty() {
                self.current.name = None;
            }
            None
        } else {
            match self.create_next(old_name) {
                Ok(id) => {
                    goal_command::clear_on_new_conversation(self.agent); // FR-091-06
                    Some(id)
                }
                Err(e) => {
                    eprintln!("Error: could not start a new conversation: {e} (staying in the current one)");
                    return;
                }
            }
        };
        self.leave_teleport();
        println!("{CLEAR_SCREEN}"); // 先清畫面，切換時的警告才看得到
        self.end("clear").await;
        self.switch_to(id, state::carry);
        self.run_session_start(id, "clear");
    }

    /// 建立新會話並處理命名；任一步失敗就移除新記錄，不切換。
    fn create_next(&self, old_name: &str) -> Result<Uuid, SessionError> {
        let store = SessionStore::with_default_dir();
        let id = Uuid::new_v4();
        // OQ-6：新會話（/clear 產生）沿用原會話的代理欄位，代理仍在使用中。
        let (original_agent, original_agent_prompt, original_agent_model, original_agent_provider) =
            self.current.id.and_then(|old| {
                // 唯讀讀取：/clear 只是取得舊會話的代理欄位，不代表使用舊會話（不累計 runs）。
                store.read_existing(&old).ok().flatten().map(|r| {
                    (r.agent, r.agent_prompt, r.agent_model, r.agent_provider)
                })
            }).unwrap_or_default();
        let named = store.load_or_create(id).and_then(|_| match (&self.current.id, old_name) {
            (Some(old), "") => match stored_name(old) {
                Some(name) => persist_session_name(&store, &id, &name),
                None => Ok(()),
            },
            (Some(old), name) => persist_session_name(&store, old, name),
            (None, _) => Ok(()),
        });
        if let Some(agent) = original_agent.as_deref() {
            let _ = persist_session_agent(
                &store,
                &id,
                agent,
                original_agent_prompt.as_deref(),
                original_agent_model.as_deref(),
                original_agent_provider.clone(),
            );
        }
        if named.is_err() {
            let _ = std::fs::remove_file(store.record_path(&id));
        }
        named.map(|_| id)
    }

    /// `/resume`：不帶參數開選單；`/resume <id>` 先以 id 解析，再以名稱精確比對（D-311，REQ-010 FR-010-12）。
    /// 找不到或重名時說明並維持原會話。
    async fn resume(&mut self, name: &str) {
        if name.is_empty() {
            let Some(id) = pick_session_interactive() else {
                println!("resume cancelled");
                return;
            };
            self.load(id).await;
            return;
        }
        // D-311：先嘗試以 id 解析；存在則直接 load，結束。
        if let Ok(id) = Uuid::parse_str(name) {
            match SessionStore::with_default_dir().read_existing(&id) {
                Ok(Some(_)) => {
                    self.load(id).await;
                    return;
                }
                Ok(None) => {
                    // id 格式正確但不存在：會話名稱本身可能長得像 UUID，繼續名稱比對
                }
                Err(e) => {
                    eprintln!("Error: could not load session {name}: {e}");
                    return;
                }
            }
        }
        // 名稱精確比對（D-297，AC-207-16 #3）
        let hits = SessionStore::with_default_dir().find_by_name(name);
        match hits.as_slice() {
            [] => eprintln!("Error: 找不到會話: {name}"),
            [hit] => match Uuid::parse_str(&hit.id) {
                Ok(id) => self.load(id).await,
                Err(_) => eprintln!("Error: 儲存的會話 id '{}' 無效", hit.id),
            },
            _ => {
                eprintln!("Error: 多個會話名為 '{name}'，請用 /resume <會話 id> 或選單選取：");
                for hit in hits {
                    println!("  {}", hit.id);
                }
            }
        }
    }

    /// 載入既有會話 `id` 並切換過去；失敗時維持原會話。
    async fn load(&mut self, id: Uuid) {
        let store = SessionStore::with_default_dir();
        if let Err(e) = oh_my_moda_agent::history::read_history(&store.messages_path(&id)) {
            eprintln!("Error: could not read session history {id}: {e}");
            return;
        }
        match store.load_existing(&id) {
            Ok(Some(_)) => {
                if replay::enabled() {
                    println!("{CLEAR_SCREEN}"); // 畫面改為選定的會話（FR-010-21）；先清除，切換時的警告才看得到
                }
                if self.current.id != Some(id) {
                    self.leave_teleport();
                    self.activate(Some(id)).await;
                }
                println!("Session: {id} (loaded)");
                replay::show(self.agent);
            }
            Ok(None) => eprintln!("Error: session not found: {id}"),
            Err(e) => eprintln!("Error: could not load session {id}: {e}"),
        }
    }

    fn leave_teleport(&self) {
        let mut agent = self.agent.lock().unwrap_or_else(|e| e.into_inner());
        agent.teleport_mode = false;
        agent.teleport_origin = None;
        agent.teleport_current = None;
    }
}

/// 會話記錄上的名稱；只讀，不更新使用時間。
fn stored_name(id: &Uuid) -> Option<String> {
    let id = id.to_string();
    SessionStore::with_default_dir().list_sessions().into_iter().find(|s| s.id == id)?.name
}
