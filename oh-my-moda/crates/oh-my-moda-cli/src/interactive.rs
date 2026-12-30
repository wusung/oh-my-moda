use crate::*;
mod paste_draft;
use crate::paste::{find_paste_start, next_paste_n, canonical};
use crate::paste::{
    BRACKETED_PASTE_END, fold_paste, is_oversized, default_cache_dir, PasteState,
};
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_cli::bottom_bar;
use oh_my_moda_cli::line_input::{NextLine, stdin_pre_typed};
use std::io::{self, BufRead};
use std::env;
use oh_my_moda_cli::welcome;
// REQ-091：`/goal` 指令處理已拆到 goal_command.rs（interactive.rs 單檔行數上限）。
mod auto_recap;
mod background_review;
mod bar_input;
mod compact_command;
mod compact_summary;
mod goal_command;
mod goal_loop;
mod network_consent;
mod plugins;
mod queued;
mod replay;
mod session_switch;
mod skill_prompt;
mod slash_disabled;
mod slash_output;
mod turn_error;
mod usage_view;
use auto_recap::{AutoRecap, WatchOutcome};
use background_review::Wake;
use queued::Unit;
use session_switch::{Current, Switch};
use oh_my_moda_agent::code_review::background::BackgroundReviews;
/// REQ-249: welcome box (FR-249-02/03); no suggestion list (FR-249-04).
pub(crate) fn display_welcome_screen(current_dir: &str, model_name: &str, agent_name: Option<&str>) {
    let ascii = oh_my_moda_agent::bullet_glyph() != "●";
    println!("{}", welcome::welcome_box(current_dir, model_name, agent_name, ascii));
    let _ = io::stdout().flush();
}

/// Interactive loop for handling slash commands.
/// `args`: already-parsed CLI arguments (passed in from `default::run` so we do
/// not re-parse `std::env::args()` mid-session).
/// `plugin_zip`: already-downloaded and validated archive from `--plugin-url`
/// (downloaded in the `None` branch so failure exits before entering the UI).
/// `mcp_config` / `strict_mcp_config`: allow-list resolved once in `async_main`.
/// `initial_prompt`: positional prompt from the command line; delivered as the first
/// user message of the interactive session (as if typed), then the session continues.
pub(crate) async fn interactive_loop(args: Args, plugin_zip: Option<tempfile::NamedTempFile>, mcp_config: McpConfig, strict_mcp_config: bool, initial_prompt: Option<String>, active_session: Option<Uuid>, is_teleport: bool) {
    // D-018: the TTY line discipline keeps ECHO; typed characters echo per
    // keystroke and erase works (FR-154-04/05 as ruled in D-018). Nothing to
    // restore on exit.
    let mut pretype_gate = render::PretypeGate::new();
    oh_my_moda_cli::line_input::enable_iutf8(); // D-020: best-effort, failure ignored
    // REQ-037: process --file specs before entering interactive loop
    // Handle VS Code Insiders built-in editor mode
    if args.vscode_insiders {
        // Use first positional argument as file path if provided
        let file_path = args.prompt.first().map(|p| std::path::PathBuf::from(p));
        handle_vscode_insiders_mode(file_path).await;
        return;
    }

    if !args.file.is_empty() {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref(), args.bare);
        if let Err(e) = startup::process_file_specs(args.file.clone(), &settings).await {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
    // FR-249-01 / AC-249-01：歡迎框前只有 Session（app.rs 已印）、各啟動警告（每條一行、不合併）、
    // 版本號與「Type /help for available commands.」，警告可介於固定三行之間。
    let (mut settings, mut warnings) = collect_startup_warnings(
        args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref(), args.bare,
    );
    crate::setup::auto_mode_notice::apply_mode_with_notice(&mut settings, args.permission_mode, &mut warnings); // D-057 閘門套用後才決定 D-070 說明
    for w in &warnings { eprintln!("{w}"); }
    println!("{}", ommd_version());
    println!("Type /help for available commands.");
    io::stdout().flush().unwrap();
    let current_dir = current_dir_display();
    let mut settings = crate::tools::with_tool_rules(settings, &args.allowed_tools, &args.disallowed_tools); // REQ-013
    crate::tools::apply_tool_selection(&mut settings, &args); // SA-017：工具清單只在此決定一次
    let settings = Arc::new(settings);
    // BOOT-2: non-slash input goes through the agent tool loop, backed by the
    // Anthropic Messages API model. --model selects the session's initial model.
    // D-056：與 -p 共用 settings.model_name()；ANTHROPIC_MODEL 只當舊名，見 settings.rs。
    let model_name = args.model.clone().unwrap_or_else(|| settings.model_name());

    let mut current_model = model_name.clone();
    // 先用 settings 模型建立 agent（可能為空），代理解析後再確定最終模型（OQ-3）。
    let initial_model = build_model(&settings, None);
    let mut paste_state = PasteState::new(args.paste_cache_dir.clone().unwrap_or_else(default_cache_dir));
    let mut agent = Agent::new(initial_model, settings.clone()).with_bare(args.bare).with_mid_turn_inbox(oh_my_moda_cli::input_queue::mid_turn_inbox(&paste_state));
    // REQ-197-01：session 啟動時建立 scratchpad（session-id 與 ~/.moda/sessions/<id> 一致）。
    if let Some(id) = active_session { agent.init_scratchpad(&id); }
    crate::tools::register_mcp_tools(&mut agent, &*settings, &mcp_config, strict_mcp_config, args.restricted, oh_my_moda_agent::tool::StartMode::Background).await; // FR-319-18：互動模式不等 MCP
    agent.prompt_suggestions = args.prompt_suggestions;
    // REQ-035：--agent / 設定 `agent` 套用到主會話（-p 與互動模式共用 session_agent）。
    let session_agent::ApplyResult { agent: sa, model_name, initial_prompt: agent_initial_prompt } =
        crate::session_agent::apply_cli_session_agent(
            &mut agent,
            &settings,
            &args,
            &active_session,
            true,
        )
        .await;
    // initialPrompt 前置於使用者 prompt（`<initialPrompt>\n\n<prompt>`）；--resume 接回時不再送（OQ-6 point 9）。
    let mut pending_initial_prompt = match (&agent_initial_prompt, &initial_prompt) {
        (Some(ip), Some(pp)) => Some(format!("{ip}\n\n{pp}")),
        _ => agent_initial_prompt.clone().or(initial_prompt.clone()),
    };
    current_model = model_name.clone();
    agent.model = build_model(&settings, Some(&model_name));
    // 歡迎畫面：在代理與模型解析後顯示，以正確顯示最終模型與 @<name>（FR-035-09）。
    display_welcome_screen(&current_dir, &current_model, sa.as_ref().map(|s| s.name.as_str()));
    (agent.system_prompt_append, agent.system_prompt_replace) = (args.append_system_prompt.clone(), args.system_prompt.clone());
    plugins::load_interactive_plugins(&mut agent, &args, plugin_zip.as_ref());
    let mut current = Current::at_startup(active_session, args.name.clone());
    oh_my_moda_cli::statusline::init(oh_my_moda_cli::statusline::SessionInfo::new(active_session, ommd_version(), current.shown_name().map(str::to_string)).with_agent(sa.as_ref().map(|s| s.name.clone())), settings.statusline.clone(), !args.safe_mode); // REQ-076（SA-096）
    crate::session_plugins::load_installed_plugins(&mut agent, args.safe_mode, args.bare); // D-092：在 --plugin-dir/--plugin-url 之後，明確指定者優先
    // 工具過濾須在 MCP 與外掛登記之後（A.2）。
    if let Some(ref sa) = sa {
        oh_my_moda_agent::subagent::session_agent::apply_to_agent(&mut agent, sa);
    }
    // REQ-200: render tool calls/results and intermediate model text in the
    // interactive session only. --print / --output-format never enable this,
    // keeping their output byte-identical (FR-200-07).
    agent.render_tool_events = true; network_consent::enable(&agent); // SA-336
    attach_history(&mut agent, active_session, is_teleport, oh_my_moda_agent::tool::worktree_access::state::bind);
    crate::tools::apply_skill_flags(&mut agent, &args); // REQ-291
    let agent = Arc::new(std::sync::Mutex::new(crate::tools::drop_denied_tools(agent))); // REQ-013：裸名 deny 的工具自模型移除

    // Initialize SlashCommandHandler
    let subagent_manager = agent.lock().unwrap().subagent_manager.clone();
    let mut slash_handler = SlashCommandHandler::new(
        agent.lock().unwrap().model.as_ref(),
        load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref(), args.bare),
        subagent_manager.clone(),
        agent.clone(),
        active_session,
    ); slash_handler.commands_disabled = args.disable_slash_commands; // REQ-027

    let mut recap = AutoRecap::new();
    let mut pending_prompt = pending_initial_prompt.take();
    // REQ-201 FR-201-02：啟用 bracketed paste（DECSET 2004），讓終端將貼上包裝在
    // ESC[200~ … ESC[201~ 內；僅在互動 TTY 下啟用，離開迴圈時恢復。
    let bracketed_enabled = render::interactive();
    if bracketed_enabled {
        print!("\x1b[?2004h");
        let _ = io::stdout().flush(); oh_my_moda_cli::bottom_bar::set_bracketed_paste(true);
    }
    // REQ-201：預先輸入（首個 prompt 前 stdin 已有資料）各行各自提交；貼上爆發才合併為單一單元（FR-201-02，AC-201-01/05）。
    let stdin_pre_typed = stdin_pre_typed();
    /// bracketed paste 進行中的待合併狀態：(ESC[200~ 之前的一般文字，貼上內容累積)。
    /// before 與折疊佔位符及 201~ 後的文字合併為單一輸入單元，一次貼上不拆成多次提交（FR-201-02，AC-201-03）。
    let mut paste_session: Option<(String, String, usize)> = None;
    let restore_bracketed = || {
        if bracketed_enabled {
            print!("\x1b[?2004l");
            let _ = io::stdout().flush(); oh_my_moda_cli::bottom_bar::set_bracketed_paste(false);
        }
    };
    let _bar = bottom_bar::session(); // SA-210：離開迴圈（含 panic）時還原捲動區域
    replay::show(&agent); // SA-335：恢復的會話先顯示先前的對話
    // REQ-201：貼上的單一提交在模型呼叫失敗後，省略下一輪提示符（AC-201-05 只顯示一次提交）。
    let mut skip_next_prompt = false;
    'repl: loop {
        background_review::deliver(&slash_handler, &agent, current.id, &mut recap).await; network_consent::deliver(&slash_handler, &agent, current.id, &mut recap).await; // D-088、SA-336
        goal_loop::resume(&agent).await; // D-198：排隊訊息處理完後才決定是否接續 goal
        // 貼上後模型錯誤時省略逐行提示符（AC-201-05）；固定底部區（REQ-207 FR-207-14）一律顯示。
        if !std::mem::take(&mut skip_next_prompt) || bottom_bar::active() {
            goal_command::repl_bottom_prompt(&agent, current.shown_name(), pending_prompt.is_some());
        }
        // D-198：先處理排隊的訊息，處理完才顯示提示框等待輸入；命令列的初始 prompt 最先送出。
        let queued = if pending_prompt.is_none() {
            queued::take(&mut paste_state, &mut pretype_gate)
        } else {
            None
        };

        // REQ-201：收集本次讀取產生的輸入單元（FR-201-02）。
        let read = || {
            read_stdin_units(
                &mut pending_prompt,
                render::interactive(),
                stdin_pre_typed,
                &mut paste_session,
                &mut paste_state,
                (&mut recap, current.id, &slash_handler.background_reviews, &agent), // REQ-092：監看終端焦點；D-088：背景審查完成
            )
            .map(|raws| raws.into_iter().map(Unit::typed).collect())
        };
        let Some(inputs) = queued.or_else(read) else {
            restore_bracketed();
            println!("Goodbye!");
            break 'repl;
        };

        bottom_bar::after_input();

        // 將每個輸入單元交給 agent（REQ-201 FR-201-03/04/06/07、NFR-154-04）。
        let mut should_continue = true;
        for unit in inputs {
            unit.echo();
            let Some(input) = queued::submit(&unit.raw, &paste_state, &mut pretype_gate) else { continue };
            let input = network_consent::on_message(input.as_str(), &agent);
            // The TTY already echoed the line (D-018); replay needs its own copy on non-TTY stdin.
            if args.replay_user_messages && !render::interactive() {
                println!("{}", input);
            }
            if input.is_empty() || slash_disabled::report(args.disable_slash_commands, input) {
                continue;
            }
            if input == "/model" || input.starts_with("/model ") {
                handle_model_command(input, &settings, &mut current_model, &agent).await;
                continue;
            }
            // D-124：/clear、/reset、/new、/resume、/teleport 共用同一條會話切換路徑。
            let mut switch = Switch {
                agent: &agent, handler: &mut slash_handler, recap: &mut recap,
                current: &mut current, no_persistence: args.no_session_persistence,
            };
            if session_switch::command(input, &mut switch) {
                continue;
            }
            let is_paste_input = unit.raw.starts_with("[Pasted text");
            let mut quiet = false;
            if !handle_input_line(input, unit.earlier, &slash_handler, &agent, current.id, &mut recap, &mut quiet).await
            {
                restore_bracketed();
                queued::report_unsent();
                should_continue = false;
                break;
            }
            if is_paste_input && quiet {
                skip_next_prompt = true;
            }
        }
        if !should_continue {
            break 'repl;
        }
    }
}

/// 讀取下一組輸入單元（FR-201-02）；bracketed paste 跨多次 read_line 時合併為一個單元，`None`=EOF。
fn read_stdin_units(
    pending_prompt: &mut Option<String>,
    is_interactive: bool,
    stdin_pre_typed: bool,
    paste_session: &mut Option<(String, String, usize)>,
    paste_state: &mut PasteState,
    (recap, active_session, reviews, agent): (&mut AutoRecap, Option<Uuid>, &BackgroundReviews, &Arc<std::sync::Mutex<Agent>>),
) -> Option<Vec<String>> {
    let _leave = oh_my_moda_cli::statusline::LeavePromptOnDrop; // REQ-076：讀到輸入即停止就地改寫狀態列
    // SA-074 / REQ-016 AC-016-01：初始 prompt（含 `--run --print "<p>"`）一律送出，不只回顯。
    if let Some(q) = pending_prompt.take() {
        if !bottom_bar::active() { println!("{q}"); }
        return Some(vec![format!("{q}\n")]);
    }
    // REQ-016 FR-016-03：等待提示列輸入期間接管 Ctrl+C（第一次提示、第二次正常結束 rc 0）。
    let sigint = crate::prompt_sigint::PromptSigint::install(is_interactive);
    // SA-210：固定底部區自行讀鍵並重繪輸入列；未啟用時照一般讀行。
    match bar_input::read(recap, active_session, reviews, agent) {
        bar_input::Read::Unused => {}
        bar_input::Read::Wake => return Some(vec![]),
        bar_input::Read::Eof => return None,
        bar_input::Read::Raw(raw) => {
            crate::prompt_sigint::reset();
            let mut inputs = Vec::new();
            process_stdin_line(&raw, paste_session, paste_state, &mut inputs);
            return Some(inputs);
        }
    }
    // REQ-081：剛顯示 `/usage` 時監看 d／w／r。REQ-092 FR-092-01/02：失焦後回來且符合條件時顯示自動 recap（顯示後重印提示列）。
    match usage_view::watch(reviews).unwrap_or_else(|| auto_recap::watch_idle_focus(recap, active_session, reviews)) {
        WatchOutcome::Proceed => {}
        WatchOutcome::Wake => return Some(vec![]),
        WatchOutcome::Recap(line) => {
            println!("\r\x1b[2K{line}");
            return Some(vec![]);
        }
        WatchOutcome::Eof => return None,
    }
    // D-088：背景審查完成時不必等使用者輸入，回到迴圈開頭注入 task notification。
    if background_review::wait_for_input(reviews, is_interactive) != Wake::Input {
        return Some(vec![]);
    }
    let next = oh_my_moda_cli::line_input::next_stdin_line(is_interactive);
    drop(sigint);
    match next {
        // 管線輸入已讀完但審查未完：等結果交付後再結束，不丟棄審查。
        NextLine::Eof if !is_interactive && reviews.wait_ready() => Some(vec![]),
        NextLine::Eof => None,
        NextLine::Skip => Some(vec![]),
        NextLine::Line(raw) => {
            let mut raw = auto_recap::strip_focus_seqs(raw); // REQ-092
            crate::prompt_sigint::reset();
            // 預先輸入不做 drain 併入（各行各自提交）；阻塞後資料塊視為貼上爆發（FR-201-02，AC-201-01/05）。
            if oh_my_moda_cli::line_input::may_drain_stdin(is_interactive, stdin_pre_typed) {
                drain_available_stdin(&mut raw, false);
            }
            let mut inputs = Vec::new();
            process_stdin_line(&raw, paste_session, paste_state, &mut inputs);
            // bracketed paste 結束標記 ESC[201~ 無 `\n`；paste 進行中以 cbreak mode 續讀至完成（AC-201-01）。
            while paste_session.is_some() {
                let mut more = String::new();
                drain_available_stdin(&mut more, true);
                if more.is_empty() {
                    break;
                }
                process_stdin_line(&more, paste_session, paste_state, &mut inputs);
            }
            Some(inputs)
        }
    }
}

/// 目前目錄的顯示形式：家目錄縮寫為 `~/...`，取得失敗則用 `"."`。
fn current_dir_display() -> String {
    env::current_dir()
        .map(|dir| {
            if let Some(home) = dirs::home_dir() {
                if let Ok(relative) = dir.strip_prefix(&home) {
                    format!("~/{}", relative.display())
                } else {
                    dir.display().to_string()
                }
            } else {
                dir.display().to_string()
            }
        })
        .unwrap_or_else(|_| ".".to_string())
}

/// 處理一個輸入單元（REQ-016）。`earlier`：同一回合中排在 `input` 之前的訊息（D-198），只用於一般訊息。
/// `/` 開頭交給 slash handler，其餘交給 agent 執行；`exit`/`quit`/`/exit`/`/quit`
/// 視為結束訊號（FR-016-03），回傳 `false` 表示主迴圈應優雅結束並回傳 exit code 0。
/// 回傳 `(should_continue, model_error)`：`should_continue=false` 表示主迴圈應結束；
/// `model_error=true` 表示模型呼叫失敗（ caller 可據此決定是否省略下一輪提示符，避免在
/// 貼上單一提交後模型錯誤時額外印出 `> `，保持 AC-201-05 的「僅提交一次」觀感）。
async fn handle_input_line(
    input: &str,
    earlier: Vec<String>,
    slash_handler: &SlashCommandHandler,
    agent: &std::sync::Arc<std::sync::Mutex<Agent>>,
    active_session: Option<Uuid>,
    recap: &mut AutoRecap,
    model_err: &mut bool,
) -> bool {
    *model_err = false;
    let is_exit = input == "exit" || input == "quit"
        || input == "/exit" || input == "/quit";

    // `/recap`: manual one-line recap (REQ-092-03). Always available; the
    // sessionRecap setting only gates automatic recap (FR-092-04).
    if input == "/recap" {
        let store = SessionStore::with_default_dir();
        match active_session {
            Some(id) => {
                let summary = commands::recap::generate_summary_for_session(&store, &id);
                println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&summary));
            }
            None => {
                println!("尚無可摘要的會話。");
            }
        }
        return true;
    }
    // REQ-092 FR-092-04：`/config sessionRecap [on|off]` 開關（自動 recap）。
    if let Some(out) = commands::recap::config_command(input) {
        println!("{out}");
        return true;
    }

    // REQ-091 /goal and REQ-094 /autocompact operate on the live agent, so handle
    // them directly rather than via the slash handler's temporary agent copy.
    if input == "/goal" || input.starts_with("/goal ") {
        return goal_loop::command(input, &agent).await;
    }
    if input == "/autocompact" || input.starts_with("/autocompact ") {
        return commands::autocompact::handle(input, agent);
    }
    if input == "/compact" || input.starts_with("/compact ") {
        return compact_command::command(input, agent, active_session).await;
    }
    if let Some(refusal) = slash_handler.top_level_skill_refusal(input) {
        println!("{refusal}");
        return true;
    }

    if usage_view::command(input, slash_handler, agent).await { return true; } // REQ-081
    let original = earlier.iter().map(String::as_str).chain([input]).collect::<Vec<_>>().join("\n");
    // D-102：頂層 /<技能> 取得技能內文後與一般訊息相同，送進模型（與 /skill <名稱> 同一查找路徑）。
    let is_command = input.starts_with('/') && !slash_handler.commands_disabled;
    let skill_prompt = if is_command { skill_prompt::expand(input, slash_handler, agent, active_session).await } else { Ok(None) };
    let Ok(skill_prompt) = skill_prompt else { return true }; // 內嵌命令沒有放行、失敗或被中止（SA-331）
    let input = skill_prompt.as_deref().unwrap_or(input);
    if skill_prompt.is_none() && is_command {
        slash_output::print(input, slash_handler.handle_command(input).await);
        return !is_exit;
    }
    if is_exit {
        return false;
    }
    if crate::setup::model_unset::block_unset_turn(agent).await { return true; } // D-064：未設模型不送請求
    let prompts: Vec<String> = earlier.into_iter().chain([input.to_string()]).collect();
    let result = goal_loop::run_turn(agent, prompts.clone(), &original, active_session).await; // SA-118：可中斷
    if result.is_err() {
        *model_err = true;
    } else {
        recap.note_turn();
    }
    // REQ-091：輸出結果；有 active goal 時評估並自動續行（goal_loop.rs）。
    goal_loop::drive(&agent, prompts, result).await;
    !is_exit
}

/// SA-053 / REQ-053-04：傳送模式下，bare `/teleport` 返回原會話；
/// 無原會話時說明目前目標並給出用法。
fn handle_teleport_return(ctx: &mut Switch<'_>) {
    let mut agent = ctx.agent.lock().expect("agent lock poisoned");
    match agent.teleport_origin.take() {
        Some(id) => {
            agent.teleport_current = Some(id);
            agent.teleport_mode = false;
            drop(agent);
            ctx.activate(Some(id));
            println!("已返回原會話 {}（傳送模式結束）。", id);
        }
        None => {
            let hint = match agent.teleport_current {
                Some(id) => format!("目前傳送目標會話 {id}；用法：`/teleport <session-id>` 切換會話，`/teleport` 返回原會話。"),
                None => "尚未進入傳送模式；用法：`/teleport <session-id>` 切換會話，`/teleport` 返回原會話。".to_string(),
            };
            if agent.teleport_mode {
                println!("傳送模式中：{hint}");
            } else {
                println!("{hint}");
            }
        }
    }
}

/// SA-053 / REQ-053-02/04：`/teleport <session-id>` 切換至指定會話（UUID 或精確名稱）。
/// 目標必須已存在；切換前將目前會話記為可返回的原會話。
fn handle_teleport_to(ctx: &mut Switch<'_>, target: &str) {
    let store = SessionStore::with_default_dir();
    let id = match Uuid::parse_str(target) {
        Ok(id) => id,
        Err(_) => {
            let hits = store.find_by_name(target);
            match hits.len() {
                0 => {
                    eprintln!("Error: 找不到會話: {target}");
                    return;
                }
                1 => match Uuid::parse_str(&hits[0].id) {
                    Ok(id) => id,
                    Err(_) => {
                        eprintln!("Error: 儲存的會話 id '{}' 無效", hits[0].id);
                        return;
                    }
                },
                _ => {
                    eprintln!("Error: 多個會話名為 '{target}'，請指定 session id");
                    return;
                }
            }
        }
    };
    match store.load_existing(&id) {
        Ok(Some(_)) => {}
        Ok(None) => {
            eprintln!("Error: 找不到會話: {target}");
            return;
        }
        Err(e) => {
            eprintln!("Error: {e}");
            return;
        }
    }
    {
        let mut agent = ctx.agent.lock().expect("agent lock poisoned");
        agent.teleport_origin = agent.teleport_current;
        agent.teleport_current = Some(id);
        agent.teleport_mode = true;
    }
    ctx.activate(Some(id));
    println!("已傳送至會話 {id}。");
}

/// 讀取 stdin 目前核心緩衝區內「已可用」的完整行，併入 `buf`；不阻塞。
/// 僅在互動 TTY 下使用：將一次貼上爆發的多行合併為單一 stdin 資料塊（FR-201-02，AC-201-05）。
#[cfg(unix)]
/// 續讀 stdin 剩餘資料塊並併入 `buf`；bracketed paste 進行中切換 cbreak mode，
/// 以讀取無 `\n` 結尾的 ESC[201~（AC-201-01）。
#[cfg(unix)]
fn drain_available_stdin(buf: &mut String, in_bracketed_paste: bool) {
    use std::os::fd::AsRawFd;
    let fd = std::io::stdin().as_raw_fd();
    // REQ-092：焦點監看交回的預先輸入（pending）屬於同一波資料，先併入。
    buf.push_str(&String::from_utf8_lossy(&oh_my_moda_ui::stdin_gate::take_pending_bytes()));
    if in_bracketed_paste {
        drain_available_stdin_paste(buf, fd);
        return;
    }
    // 鎖定 stdin 並在整個續讀期間重用同一個 StdinLock，避免內部緩衝區
    // 的未讀數據靜默丟失（FR-201-02，AC-201-05）。
    let mut locked = std::io::stdin().lock();
    let mut more = String::new();
    loop {
        let readable = unsafe {
            let mut pfd: libc::pollfd = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            libc::poll(&mut pfd, 1, 0) > 0 && pfd.revents & libc::POLLIN != 0
        };
        if !readable {
            break;
        }
        more.clear();
        match locked.read_line(&mut more) {
            Ok(0) => break, // EOF：不再併入
            Ok(_) => {
                buf.push_str(&more);
                if !more.ends_with('\n') {
                    break; // 未完整的行：不阻塞等待，下一次 read_line 續讀
                }
            }
            Err(_) => break,
        }
    }
}

/// bracketed paste 續讀：暫時關閉 ICANON 以讀取無 `\n` 的 ESC[201~，讀完恢復 canonical mode。
#[cfg(unix)]
fn drain_available_stdin_paste(buf: &mut String, fd: std::os::fd::RawFd) {
    let mut orig_termios: Option<libc::termios> = None;
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(fd, &mut t) } == 0 {
        orig_termios = Some(t);
        t.c_lflag &= !libc::ICANON;
        t.c_cc[libc::VMIN] = 1;
        t.c_cc[libc::VTIME] = 0;
        let _ = unsafe { libc::tcsetattr(fd, libc::TCSANOW, &t) };
    }
    let _ = (|| {
        let mut locked = std::io::stdin().lock();
        let mut more: Vec<u8> = Vec::new();
        loop {
            let readable = unsafe {
                let mut pfd: libc::pollfd = libc::pollfd {
                    fd,
                    events: libc::POLLIN,
                    revents: 0,
                };
                libc::poll(&mut pfd, 1, 0) > 0 && pfd.revents & libc::POLLIN != 0
            };
            if !readable {
                break;
            }
            more.clear();
            more.resize(4096, 0);
            match locked.read(&mut more) {
                Ok(0) => break,
                Ok(n) => {
                    buf.push_str(&String::from_utf8_lossy(&more[..n]));
                }
                Err(_) => break,
            }
        }
    })();
    if let Some(t) = orig_termios {
        let _ = unsafe { libc::tcsetattr(fd, libc::TCSANOW, &t) };
    }
}

/// 非 Unix 平台無 stdin poll：不併入，行為維持單行輸入。
#[cfg(not(unix))]
fn drain_available_stdin(_buf: &mut String, _in_bracketed_paste: bool) {}

/// 貼上作業結束（`201~` 已到）：折疊貼上內容（編號 `id`），與 before／after 合併。
/// 結束標記後面有換行（Enter）才提交；否則保留為草稿，等使用者按 Enter（FR-201-01、AC-201-01）。
fn complete_paste(before: String, paste_text: &str, id: usize, after: &str, paste_state: &mut PasteState, inputs: &mut Vec<String>) {
    let folded = fold_paste(paste_state, id, paste_text);
    // 超過閾值的貼上折疊為 `[Pasted text #N +M lines]` 佔位符（FR-201-01／AC-201-01）。
    if is_oversized(paste_text) && !bottom_bar::active() {
        println!("{folded}");
        let _ = io::stdout().flush();
    }
    let combined = before + &folded + after;
    if after.contains('\n') {
        inputs.push(combined);
    } else {
        paste_draft::hold(combined);
    }
}
/// 處理一次讀到的 stdin 行（FR-201-02）：讀入的 `ESC[200~` 先改寫為 `ESC[200;N~`（每次貼上唯一編號，NFR-201-03）；
/// 有草稿時與這一行合併（FR-201-01）；無標記時整行視為一般輸入，≥2 個換行視為一次貼上（AC-201-05）。
fn process_stdin_line(
    raw: &str,
    paste_session: &mut Option<(String, String, usize)>,
    paste_state: &mut PasteState,
    inputs: &mut Vec<String>,
) {
    let canon = canonical(raw);
    if let Some((_, buf, _)) = paste_session.as_mut() {
        // 續接跨多次 read_line 的 bracketed paste 內容。
        buf.push_str(&canon);
        if let Some(pos) = buf.find(BRACKETED_PASTE_END) {
            let (before, buf, id) = paste_session.take().unwrap_or_default();
            let after = buf[pos + BRACKETED_PASTE_END.len()..].to_string();
            complete_paste(before, &buf[..pos], id, &after, paste_state, inputs);
        }
        // 尚未遇到 201~：繼續累積，本次不產出輸入單元。
        return;
    }
    let joined = paste_draft::resume(&canon);
    let raw: &str = joined.as_deref().unwrap_or(&canon);

    if let Some((pos, len, id)) = find_paste_start(raw) {
        let before = &raw[..pos];
        let rest = &raw[pos + len..];
        if let Some(end) = rest.find(BRACKETED_PASTE_END) {
            // 整個貼上在同一次 read_line 內完成。
            complete_paste(before.to_string(), &rest[..end], id, &rest[end + BRACKETED_PASTE_END.len()..], paste_state, inputs);
        } else {
            // 一次性寫入時 ESC[201~ 可能尚未到達：保留 paste_session，續累積直到遇到 ESC[201~（REQ-201 AC-201-01）。
            *paste_session = Some((before.to_string(), rest.to_string(), id));
        }
        return;
    }

    // 無 bracketed paste：同一批 stdin 資料塊內含 ≥2 個換行視為一次貼上，不拆分提交。
    // 終端 ECHO 會把剛讀取的第一行寫回 pty master；若緩衝區開頭是同一行的連續重複，
    // 合併為一行，避免單行輸入（如 /exit）被回聲重複後誤判為多行貼上而不予提交。
    let raw = collapse_echo_duplicate(raw);
    let newline_count = raw.chars().filter(|&c| c == '\n').count();
    if newline_count >= 2 {
        // 若多行中包含 slash 命令，視為 D-018 預先輸入指令，各行各自提交；
        // 否則視為貼上，合併為單一輸入單元（FR-201-02，AC-201-05，不得拆分多行貼上）。
        let has_slash_cmd = raw.lines().any(|line| line.trim_start().starts_with('/'));
        if has_slash_cmd {
            for line in raw.lines() {
                if !line.is_empty() {
                    inputs.push(line.to_string() + "\n");
                }
            }
        } else {
            let folded = fold_paste(paste_state, next_paste_n(), &raw);
            // 超過閾值的貼上折疊為佔位符：於輸入框顯示 `[Pasted text #N +M lines]`
            //（REQ-201 FR-201-01／AC-201-01／AC-201-05）。
            if is_oversized(&raw) && !bottom_bar::active() {
                println!("{folded}");
                let _ = io::stdout().flush();
            }
            inputs.push(folded);
        }
    } else {
        inputs.push(raw.to_string());
    }
}

/// 終端 ECHO 會將剛由 `read_line` 讀取的行重複寫回 pty master；緩衝區開頭若是同一行的連續重複，移除重複一份。
fn collapse_echo_duplicate(raw: &str) -> String {
    let mut lines = raw.lines();
    let Some(first) = lines.next() else { return raw.to_string() };
    let Some(second) = lines.next() else { return raw.to_string() };
    if second != first {
        return raw.to_string();
    }
    let rest: String = lines.collect::<Vec<_>>().join("\n");
    if rest.is_empty() {
        return format!("{first}\n");
    }
    format!("{first}\n{rest}\n")
}

/// `/model`：列出端點模型（標示目前者），或切換工作階段模型（REQ-175，BOOT-1b）。
/// 策略拒絕或端點上找不到時維持 current_model、印出訊息，會話繼續。
async fn handle_model_command(
    input: &str,
    settings: &oh_my_moda_config::settings::Settings,
    current_model: &mut String,
    agent: &Arc<std::sync::Mutex<Agent>>,
) {
    let requested = input["/model".len()..].trim();
    if !requested.is_empty() && !settings.model_allowed(requested) {
        if let Some(msg) = settings.model_reject_message(requested) {
            eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&msg));
        }
        return;
    }
    if !requested.is_empty() {
        // /model <name>：自訂供應商不查 moda 清單，回「尚未支援」並維持原模型（REQ-323 第 1a 批）。
        match model_access::route(settings, requested) {
            Ok(model_access::Route::Custom(u)) => {
                eprintln!(
                    "ommd: {}",
                    oh_my_moda_agent::terminal_text::for_stderr(&u.to_string())
                );
                return;
            }
            Ok(model_access::Route::Moda(name)) => {
                let probe = model_access::anthropic(settings, current_model.clone());
                match probe.list_models().await {
                    Ok(models) if models.iter().any(|m| m == &name) => {
                        *current_model = requested.to_string();
                        agent.lock().unwrap().model = build_model(&settings, Some(requested));
                        println!(
                            "Model switched to {}",
                            oh_my_moda_agent::terminal_text::for_stdout(requested)
                        );
                    }
                    Ok(models) => {
                        // requested passed the policy gate above, so the
                        // failure is "not at this endpoint", not a policy deny.
                        eprintln!(
                            "ommd: model '{}' is not available at this endpoint. Available models:",
                            oh_my_moda_agent::terminal_text::for_stderr(requested)
                        );
                        let visible: Vec<&String> = models
                            .iter()
                            .filter(|m| settings.model_allowed(m))
                            .collect();
                        if visible.is_empty() {
                            eprintln!("  (no allowed models at this endpoint)");
                        } else {
                            for m in visible {
                                eprintln!(
                                    "  {}",
                                    oh_my_moda_agent::terminal_text::for_stderr(m)
                                );
                            }
                        }
                    }
                    Err(e) => eprintln!(
                        "ommd: {}",
                        oh_my_moda_agent::terminal_text::for_stderr(&e.to_string())
                    ),
                }
            }
            Err(e) => {
                eprintln!(
                    "ommd: {}",
                    oh_my_moda_agent::terminal_text::for_stderr(&e.to_string())
                );
            }
        }
        return;
    }

    // 空請求：列出端點模型（標示目前者），行為不變。
    let probe = model_access::anthropic(settings, current_model.clone());
    match probe.list_models().await {
        Ok(models) => {
            if models.is_empty() {
                println!("The endpoint returned an empty model list.");
            } else {
                let visible: Vec<&String> = models
                    .iter()
                    .filter(|m| settings.model_allowed(m))
                    .collect();
                if visible.is_empty() {
                    println!(
                        "No models available: every endpoint model is excluded by the configured model policy (availableModels/deniedModels)."
                    );
                } else {
                    println!("Available models (* = current):");
                    for m in visible {
                        if m.as_str() == current_model.as_str() {
                            println!("* {}", oh_my_moda_agent::terminal_text::for_stdout(m));
                        } else {
                            println!("  {}", oh_my_moda_agent::terminal_text::for_stdout(m));
                        }
                    }
                }
            }
        }
        Err(e) => eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&e.to_string())),
    }
}
