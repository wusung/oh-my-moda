use crate::*;
use crate::paste::{
    BRACKETED_PASTE_END, BRACKETED_PASTE_START, expand_placeholders, fold_paste, is_oversized,
    strip_zero_width, default_cache_dir, PasteState,
};
use oh_my_moda_agent::cli_session_store::SessionStore;
use oh_my_moda_cli::line_input::NextLine;
use std::io;
use std::time::{Duration, Instant};
use oh_my_moda_cli::welcome;

/// REQ-249: welcome box (FR-249-02/03), then the suggestions block below it
/// when prompt suggestions are enabled (FR-249-04, numbered).
pub(crate) fn display_welcome_screen(current_dir: &str, model_name: &str, suggestions: Option<Vec<String>>) {
    let ascii = oh_my_moda_agent::bullet_glyph() != "●";
    println!("{}", welcome::welcome_box(current_dir, model_name, ascii));
    let block = welcome::suggestions_block(&suggestions.unwrap_or_default(), true);
    if !block.is_empty() {
        println!("{block}");
    }
    let _ = io::stdout().flush();
}

/// REQ-092: 自動 recap 的狀態與觸發判斷（從 `interactive_loop` 抽出，控制單一函式長度）。
struct AutoRecap {
    last_turn_at: Option<Instant>,
    turn_count: u32,
    recap_shown: bool,
}

impl AutoRecap {
    fn new() -> Self {
        Self {
            last_turn_at: None,
            turn_count: 0,
            recap_shown: false,
        }
    }

    /// 閒置且符合條件時顯示自動 recap（同一會話不重複顯示，never twice in a row）。
    fn maybe_show(&mut self, store: &SessionStore, active_session: Option<Uuid>) {
        let Some(id) = active_session else { return };
        let Some(at) = self.last_turn_at else { return };
        if at.elapsed() >= Duration::from_secs(commands::recap::AUTO_RECAP_IDLE_SECS)
            && self.turn_count >= commands::recap::AUTO_RECAP_MIN_TURNS
            && !self.recap_shown
        {
            println!("{}", commands::recap::generate_summary_for_session(store, &id));
            self.recap_shown = true;
        }
    }

    /// 記錄一次完成的助手回合。
    fn note_turn(&mut self) {
        self.last_turn_at = Some(Instant::now());
        self.turn_count = self.turn_count.saturating_add(1);
    }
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
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref());
        if let Err(e) = startup::process_file_specs(args.file.clone(), &settings).await {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
    // FR-249-01: 先載入設定，將 settings warning_lines 與
    // --permission-prompts auto 提示印到 stderr；app.rs 已在建立會話時
    // 印出 "Session: <id> (created)"，故啟動首三行依序含 Session、
    // warning 與 版本號，第四行才是 "Type /help for available commands."。
    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref());

    // FR-249-01: plain-text version and help lines before the welcome box
    println!("{}", ommd_version());
    println!("Type /help for available commands.");
    io::stdout().flush().unwrap();

    let current_dir = current_dir_display();
    // Apply --permission-mode flag if provided
    if let Some(mode) = args.permission_mode {
        settings.permissions.mode = mode;
    }
    let settings = Arc::new(settings);
    // BOOT-2: non-slash input goes through the agent tool loop, backed by the
    // Anthropic Messages API model. --model selects the session's initial model.
    let model_name = if let Some(model) = args.model.clone() {
        model
    } else {
        // Use "moda" as the explicit default for ommd when no model is specified via --model
        // This avoids falling back to ANTHROPIC_* variables which may be set in the environment
        // (e.g., from the Claude Code session powering this tool)
        "moda".to_string()
    };

    let mut current_model = model_name.clone();
    let initial_model = std::sync::Arc::new(build_model(&settings, Some(&model_name)));
    let mut agent = Agent::new(initial_model, settings.clone()).with_bare(args.bare);
    // REQ-197-01：session 啟動時建立 scratchpad（session-id 與 ~/.moda/sessions/<id> 一致）。
    if let Some(id) = active_session { agent.init_scratchpad(&id); }
    // Register basic tools unless in restricted mode
    if !args.restricted {
        agent.register_tool(ReadTool::new());
        agent.register_tool(WriteTool::new());
        agent.register_tool(EditTool::new());
        agent.register_tool(BashTool::new());
        agent.register_tool(FsTool::new());
        agent.register_tool(GlobTool::new());
        agent.register_tool(GrepTool::new());
        agent.register_tool(WebFetchTool::new());
    }
    agent.register_tool(oh_my_moda_agent::tool::McpTool::with_config(settings.clone(), mcp_config, strict_mcp_config, args.restricted));
    agent.prompt_suggestions = args.prompt_suggestions;
    display_welcome_screen(&current_dir, &model_name, agent.generate_suggestions(""));
    // Load custom agent types from --agents/--agents-file (REQ-006 / FR-002)
    // before `set_default_agent_type` validates --agent against registered types.
    if let Some(agents_input) = &args.agents {
        if let Err(e) = agent.subagent_manager.load_agent_types_from_json(agents_input, args.agents_file) {
            eprintln!("Warning: failed to load agent types: {}", e);
        }
    }
    agent.set_default_agent_type(args.agent.clone());
    agent.system_prompt_append = args.append_system_prompt;
    // FR-044-02/03/04: load plugins into the session before entering the loop.
    // REQ-051 / FR-051-02: plugins are disabled in safe mode.
    if !args.safe_mode {
        if let Some(plugin_dir) = args.plugin_dir.as_deref() {
            match agent.load_plugin_dir(plugin_dir) {
                Ok(n) => eprintln!("Loaded {n} plugin(s) from {plugin_dir}"),
                Err(e) => {
                    eprintln!("Error: --plugin-dir {plugin_dir}: {e}");
                    std::process::exit(1);
                }
            }
        }
    }
    // Register BashTool for /run command
    agent.register_tool(oh_my_moda_agent::tool::BashTool::new());
    // FR-045-02/03/04: load the plugin archive downloaded from --plugin-url.
    if !args.safe_mode {
        if let Some(zip) = plugin_zip {
        let path = zip.path().to_string_lossy().into_owned();
        let source = args.plugin_url.as_deref().unwrap_or(path.as_str());
        match agent.load_plugin_dir(&path) {
            Ok(n) => eprintln!("Loaded {n} plugin(s) from {source}"),
            Err(e) => {
                eprintln!("Error: --plugin-url {source}: {e}");
                std::process::exit(1);
            }
        }
        // Extracted files live in the agent-owned temp dir; drop the
        // downloaded archive now.
        }
    }
    // REQ-200: render tool calls/results and intermediate model text in the
    // interactive session only. --print / --output-format never enable this,
    // keeping their output byte-identical (FR-200-07).
    agent.render_tool_events = true;
    attach_history(&mut agent, active_session, is_teleport);
    let agent = Arc::new(std::sync::Mutex::new(agent));

    // Initialize SlashCommandHandler
    let subagent_manager = agent.lock().unwrap().subagent_manager.clone();
    let slash_handler = SlashCommandHandler::new(
        agent.lock().unwrap().model.as_ref(),
        load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref()),
        subagent_manager.clone(),
        agent.clone(),
    );

    let mut recap = AutoRecap::new();

    let mut pending_prompt = initial_prompt;
    // REQ-201 FR-201-02：啟用 bracketed paste（DECSET 2004），讓終端將貼上包裝在
    // ESC[200~ … ESC[201~ 內；僅在互動 TTY 下啟用，離開迴圈時恢復。
    let bracketed_enabled = render::interactive();
    if bracketed_enabled {
        print!("\x1b[?2004h");
        let _ = io::stdout().flush();
    }
    let mut paste_state = PasteState::new(
        args.paste_cache_dir.clone().unwrap_or_else(default_cache_dir),
    );
    /// bracketed paste 進行中的待合併狀態：(ESC[200~ 之前的一般文字，貼上內容累積)。
    /// before 與折疊佔位符及 201~ 後的文字合併為單一輸入單元，一次貼上不拆成多次提交（FR-201-02，AC-201-03）。
    let mut paste_session: Option<(String, String)> = None;
    let restore_bracketed = || {
        if bracketed_enabled {
            print!("\x1b[?2004l");
            let _ = io::stdout().flush();
        }
    };
    // REQ-201：首個 prompt 印出前探 stdin，區分「預先輸入的多行指令」與「貼上爆發續行」（D-018 / AC-201-05）。
    let stdin_pre_typed = stdin_pre_typed();
    // REQ-207 FR-207-04: fixed bottom bar status line, re-printed every turn
    // below the submitted input so it stays at the bottom of the fixed area.
    let mut bottom_status: Option<String>;
    'repl: loop {
        // REQ-092-01/02: automatic recap when idle >= 3 min, >= 3 turns,
        // sessionRecap on, and not yet shown this session (never twice).
        recap.maybe_show(&SessionStore::with_default_dir(), active_session);

        // Show session name in prompt if set (TTY only; FR-154-12)
        bottom_status = repl_bottom_prompt(&agent, args.name.as_deref());

        // REQ-201：收集本次讀取產生的輸入單元（bracketed paste 可能跨多次 next_stdin_line，
        // 完成後產生一個單元；一般行各自產生一個單元；FR-201-02）。
        let mut inputs: Vec<String> = Vec::new();
        if let Some(q) = pending_prompt.take() {
            // First iteration: under --run the print prompt is displayed as the
            // initial prompt but not submitted to the agent (REQ-016: --run keeps
            // the CLI in continuous interactive mode waiting for user input).
            if args.run {
                println!("{q}");
            } else {
                println!("{q}");
                inputs.push(format!("{q}\n"));
            }
        } else {
            // D-020: invalid UTF-8 on a TTY is warned and discarded; read
            // errors and non-TTY invalid UTF-8 still exit 1.
            match oh_my_moda_cli::line_input::next_stdin_line(render::interactive()) {
                // EOF (Ctrl-D): leave the loop; ECHO was never suspended.
                NextLine::Eof => {
                    restore_bracketed();
                    println!("Goodbye!");
                    break 'repl;
                }
                NextLine::Skip => continue,
                // NFR-154-04: pre-type buffer cap. The TTY already echoed the
                // line as it was typed (D-018); do not print it again.
                NextLine::Line(mut raw) => {
                    // stdin_pre_typed 為 true 時（首個 prompt 前資料已就緒的預先
                    // 輸入）不做貼上併入，各行逐一提交（D-018）；否則 read_line
                    // 阻塞後才到的資料視為貼上爆發續行，續讀核心緩衝區（AC-201-05）。
                    if !stdin_pre_typed && render::interactive() {
                        drain_available_stdin(&mut raw);
                    }
                    process_stdin_line(
                        &raw,
                        &mut paste_session,
                        &mut paste_state,
                        &mut inputs,
                    );
                }
            }
        }

        // REQ-207 FR-207-04: print the fixed bottom status line below the input
        // line so it stays at the bottom of the fixed area.
        if render::interactive() {
            if let Some(ref status) = bottom_status {
                println!("{status}");
            }
        }
        // 將每個輸入單元：還原佔位符（快取已遺失則移除並通知）、移除零寬字元、
        // 並受 pre-type 緩衝上限約束（REQ-201 FR-201-03/04/06/07、NFR-154-04）。
        for raw in inputs.drain(..) {
            let mut input = expand_placeholders(&paste_state, &raw);
            input = strip_zero_width(&input).trim().to_string();
            // NFR-154-04: enforce the pre-type buffer cap. The kernel line
            // discipline has already echoed the line as it was typed (D-018);
            // do not print it again.
            pretype_gate.admit(&mut input);
            let input = input.trim();
            // The TTY already echoed the line as it was typed (D-018); replay
            // mode only needs its own copy on non-TTY stdin.
            if args.replay_user_messages && !render::interactive() {
                println!("{}", input);
            }
            if input.is_empty() {
                continue;
            }

            if input == "/model" || input.starts_with("/model ") {
                handle_model_command(input, &settings, &mut current_model, &agent).await;
                continue;
            }

            // REQ-010 / FR-010-13: /resume opens the picker and switches this
            // session's history to the chosen session.
            if input == "/resume" {
                match pick_session_interactive() {
                    Some(id) => {
                        let store = SessionStore::with_default_dir();
                        match store.load_existing(&id) {
                            Ok(Some(rec)) => {
                                attach_history(&mut agent.lock().unwrap(), Some(id), false);
                                println!("Session: {} (loaded)", rec.id);
                            }
                            _ => {
                                eprintln!("Error: session not found: {}", id);
                            }
                        }
                    }
                    None => {
                        println!("resume cancelled");
                    }
                }
                continue;
            }

            if !handle_input_line(input, &slash_handler, &agent, active_session, &mut recap)
                .await
            {
                restore_bracketed();
                break 'repl;
            }
        }
    }
}

/// 目前目錄的顯示形式：家目錄縮寫為 `~/...`，取得失敗則用 `"."`。
/// 從 `interactive_loop` 拆出，避免單一函式超過 AGENTS.md 模組化上限。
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

/// REQ-207 FR-207-04：固定底部區的輸入提示符與狀態列（TTY 時每輪印一次；
/// 非 TTY 不印，回傳 None）。從 `interactive_loop` 拆出，同樣為了函式長度上限。
fn repl_bottom_prompt(agent: &std::sync::Arc<std::sync::Mutex<Agent>>, name: Option<&str>) -> Option<String> {
    if !render::interactive() {
        return None;
    }
    let agents = agent.lock().unwrap().subagent_manager.list_subagents().len();
    render::fixed_bottom_divider().ok();
    print!("{}", render::input_prompt(name));
    let _ = io::stdout().flush();
    // REQ-091-12: status line shows `◎ /goal active` with elapsed time.
    let goal_status = oh_my_moda_agent::goal::goal_state(&agent.lock().unwrap().goal).map(|g| {
        format!(
            "◎ /goal active ({}s, {} rounds)",
            oh_my_moda_agent::goal::elapsed_seconds(g.started_at),
            g.rounds
        )
    });
    let base = render::fixed_bottom_status(agents);
    match goal_status {
        Some(gs) => Some(format!("{base}  {gs}")),
        None => Some(base),
    }
}

/// 處理一個輸入單元（REQ-016）。
/// `/` 開頭交給 slash handler，其餘交給 agent 執行；`exit`/`quit`/`/exit`/`/quit`
/// 視為結束訊號（FR-016-03），回傳 `false` 表示主迴圈應優雅結束並回傳 exit code 0。
async fn handle_input_line(
    input: &str,
    slash_handler: &SlashCommandHandler,
    agent: &std::sync::Arc<std::sync::Mutex<Agent>>,
    active_session: Option<Uuid>,
    recap: &mut AutoRecap,
) -> bool {
    let is_exit = input == "exit" || input == "quit"
        || input == "/exit" || input == "/quit";

    // `/recap`: manual one-line recap (REQ-092-03). Always available; the
    // sessionRecap setting only gates automatic recap (FR-092-04).
    if input == "/recap" {
        let store = SessionStore::with_default_dir();
        match active_session {
            Some(id) => {
                println!("{}", commands::recap::generate_summary_for_session(&store, &id));
            }
            None => {
                println!("尚無可摘要的會話。");
            }
        }
        return true;
    }

    // SA-053 / REQ-053-04：`/teleport` 在傳送模式下提供返回或切換會話的途徑，
    // 直接操作本 agent（不經 slash handler 的暫存副本）。
    if input == "/teleport" {
        return handle_teleport_return(agent);
    }
    if let Some(target) = input.strip_prefix("/teleport ") {
        let target = target.trim();
        if target.is_empty() {
            return handle_teleport_return(agent);
        }
        return handle_teleport_to(agent, target).await;
    }

    // REQ-091: /goal operates on the live agent (goal state persists in the
    // session), so handle it directly rather than via the slash handler's
    // temporary agent copy.
    if input == "/goal" || input.starts_with("/goal ") {
        return handle_goal_command(input, &agent);
    }

    if input.starts_with('/') {
        match slash_handler.handle_command(input).await {
            Ok(output) => println!("{}", output),
            Err(e) => eprintln!("Error: {}", e),
        }
        return !is_exit;
    }
    if is_exit {
        return false;
    }
    let result = agent.lock().unwrap().run(input.to_string(), None).await;
    match result {
        Ok(answer) => {
            recap.note_turn();
            let _ = render::assistant_block(&answer);
            // REQ-091-02: evaluate the active goal at the end of each round
            // (session-scoped prompt-based Stop hook semantics).
            {
                let mut guard = agent.lock().unwrap();
                let model = guard.model.clone();
                if let Some(msg) = oh_my_moda_agent::goal::evaluate(&mut guard.goal, &input, &model).await {
                    println!("{msg}");
                }
            }
        }
        Err(e) => eprintln!("ommd: {}", e),
    }
    true
}

/// REQ-091: handle `/goal` (set / show / clear) on the live agent.
///
/// - `/goal` (no args): show condition, status, elapsed, rounds, tokens, reason.
/// - `/goal clear|stop|off|reset|none|cancel`: clear the active goal.
/// - `/goal <condition>`: set a new goal (replaces any previous one).
fn handle_goal_command(input: &str, agent: &std::sync::Arc<std::sync::Mutex<Agent>>) -> bool {
    let mut guard = agent.lock().expect("agent lock poisoned");
    let rest = input["/goal".len()..].trim();

    if rest.is_empty() {
        match oh_my_moda_agent::goal::goal_state(&guard.goal) {
            Some(g) => {
                println!("Goal: {}", g.condition);
                println!("Status: {:?}", g.status);
                println!(
                    "Elapsed: {}s",
                    oh_my_moda_agent::goal::elapsed_seconds(g.started_at)
                );
                println!("Rounds: {}", g.rounds);
                println!("Tokens: {}", g.tokens);
                if let Some(r) = &g.last_reason {
                    println!("Last reason: {r}");
                }
                if let Some(o) = &g.outcome {
                    println!(
                        "Outcome: {:?} after {} rounds ({}s){}",
                        o.status,
                        o.rounds,
                        o.elapsed_seconds,
                        o.reason
                            .as_deref()
                            .map(|r| format!(" — {r}"))
                            .unwrap_or_default()
                    );
                }
            }
            None => println!("No goal set."),
        }
        return true;
    }

    let sub = rest.split_whitespace().next().unwrap_or("");
    match sub {
        "clear" | "stop" | "off" | "reset" | "none" | "cancel" => {
            match oh_my_moda_agent::goal::drop_goal(&mut guard.goal) {
                Some(condition) => println!("Goal cleared: {condition}"),
                None => println!("No goal set."),
            }
        }
        _ => {
            let condition = rest.to_string();
            match oh_my_moda_agent::goal::set_goal(&mut guard.goal, condition.clone()) {
                oh_my_moda_agent::goal::GoalSetResult::Set => println!("Goal set: {condition}"),
                oh_my_moda_agent::goal::GoalSetResult::Empty => {
                    println!("Goal condition must not be empty.");
                }
            }
        }
    }
    true
}

/// SA-053 / REQ-053-04：傳送模式下，bare `/teleport` 返回原會話；
/// 無原會話時說明目前目標並給出用法。
fn handle_teleport_return(agent: &std::sync::Arc<std::sync::Mutex<Agent>>) -> bool {
    let mut agent = agent.lock().expect("agent lock poisoned");
    match agent.teleport_origin.take() {
        Some(id) => {
            agent.teleport_current = Some(id);
            agent.teleport_mode = false;
            attach_history(&mut *agent, Some(id), false);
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
    true
}

/// SA-053 / REQ-053-02/04：`/teleport <session-id>` 切換至指定會話（UUID 或精確名稱）。
/// 目標必須已存在；切換前將目前會話記為可返回的原會話。
async fn handle_teleport_to(
    agent: &std::sync::Arc<std::sync::Mutex<Agent>>,
    target: &str,
) -> bool {
    let store = SessionStore::with_default_dir();
    let id = match Uuid::parse_str(target) {
        Ok(id) => id,
        Err(_) => {
            let hits = store.find_by_name(target);
            match hits.len() {
                0 => {
                    eprintln!("Error: 找不到會話: {target}");
                    return true;
                }
                1 => match Uuid::parse_str(&hits[0].id) {
                    Ok(id) => id,
                    Err(_) => {
                        eprintln!("Error: 儲存的會話 id '{}' 無效", hits[0].id);
                        return true;
                    }
                },
                _ => {
                    eprintln!("Error: 多個會話名為 '{target}'，請指定 session id");
                    return true;
                }
            }
        }
    };
    match store.load_existing(&id) {
        Ok(Some(_)) => {}
        Ok(None) => {
            eprintln!("Error: 找不到會話: {target}");
            return true;
        }
        Err(e) => {
            eprintln!("Error: {e}");
            return true;
        }
    }
    let mut agent = agent.lock().expect("agent lock poisoned");
    agent.teleport_origin = agent.teleport_current;
    agent.teleport_current = Some(id);
    agent.teleport_mode = true;
    attach_history(&mut *agent, Some(id), false);
    println!("已傳送至會話 {id}。");
    true
}

/// 讀取 stdin 目前核心緩衝區內「已可用」的完整行，併入 `buf`；不阻塞。
/// 僅在互動 TTY 下使用：將一次貼上爆發的多行合併為同一個 stdin 資料塊，
/// 好讓「≥2 個換行視為一次貼上」的啟示法成立（FR-201-02，AC-201-05）。
/// 正規格式終端上 poll 回報可讀時 read_line 不會阻塞（已有一整行可讀）；
/// 若讀到未以換行結尾的內容，停止併入，避免提前提交未完整的輸入。
#[cfg(unix)]
fn drain_available_stdin(buf: &mut String) {
    use std::os::fd::AsRawFd;
    let fd = std::io::stdin().as_raw_fd();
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
        match std::io::stdin().read_line(&mut more) {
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

/// 非 Unix 平台無 stdin poll：不併入，行為維持單行輸入。
#[cfg(not(unix))]
fn drain_available_stdin(_buf: &mut String) {}

/// stdin 緩衝區是否已有可讀資料（不阻塞）。
/// 用於區分「預先輸入的多行指令」（read_line 不會阻塞，各行各自提交）與
/// 「read_line 阻塞後才到的貼上爆發」（阻塞後續行已到，續讀併為單一單元）。
#[cfg(unix)]
fn stdin_has_buffered_data() -> bool {
    use std::os::fd::AsRawFd;
    let fd = std::io::stdin().as_raw_fd();
    let mut pfd: libc::pollfd = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    unsafe { libc::poll(&mut pfd, 1, 0) > 0 && pfd.revents & libc::POLLIN != 0 }
}

#[cfg(not(unix))]
fn stdin_has_buffered_data() -> bool {
    false
}

/// REQ-201：首個 prompt 印出前探 stdin。在互動 TTY 下等待最多 100 ms，若 stdin
/// 已有資料則視為使用者預先輸入多行指令（各行各自提交）；否則第一次 read_line
/// 阻塞後到的資料視為貼上爆發續行（D-018 / AC-201-05）。
fn stdin_pre_typed() -> bool {
    if !render::interactive() {
        return false;
    }
    let mut waited = 0;
    while waited < 20 && !stdin_has_buffered_data() {
        std::thread::sleep(Duration::from_millis(5));
        waited += 5;
    }
    stdin_has_buffered_data()
}

/// 非阻塞嘗試讀取 stdin 的下一行。用於 bracketed paste 開始後，立即檢查緊隨的
/// ESC[201~ 是否已到達 pty slave（一次性寫入時可能尚未就緒），避免貼上結束
/// 標記被 drain 過早斷開而遺失（REQ-201 AC-201-01）。
#[cfg(unix)]
fn try_read_stdin_line() -> Option<String> {
    use std::os::fd::AsRawFd;
    let fd = std::io::stdin().as_raw_fd();
    let mut pfd: libc::pollfd = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    if unsafe { libc::poll(&mut pfd, 1, 0) } > 0 && pfd.revents & libc::POLLIN != 0 {
        let mut line = String::new();
        match std::io::stdin().read_line(&mut line) {
            Ok(0) => None,
            Ok(_) => Some(line),
            Err(_) => None,
        }
    } else {
        None
    }
}

#[cfg(not(unix))]
fn try_read_stdin_line() -> Option<String> {
    None
}

/// 完成一個跨多次 read_line 的 bracketed paste。`buf` 已剔除 ESC[200~ 且含貼上內容
/// 與 ESC[201~；將貼上內容折疊並與 `before`（200~ 前的一般文字）和 `after`
///（201~ 後的文字）合併為單一輸入單元（FR-201-02，AC-201-01/03）。
fn complete_bracketed(
    before: String,
    buf: &str,
    paste_state: &mut PasteState,
    inputs: &mut Vec<String>,
) {
    let pos = buf.find(BRACKETED_PASTE_END).expect("bracketed end marker must be present");
    let paste_text = buf[..pos].to_string();
    let after = buf[pos + BRACKETED_PASTE_END.len()..].to_string();
    let folded = fold_paste(paste_state, &paste_text);
    // 超過閾值的貼上折疊為佔位符：於輸入框顯示 `[Pasted text #N +M lines]`
    //（REQ-201 FR-201-01／AC-201-01），讓終端螢幕可觀察到貼上已被折疊。
    if is_oversized(&paste_text) {
        println!("{folded}");
        let _ = io::stdout().flush();
    }
    let combined = before + &folded + &after;
    inputs.push(combined);
}

/// - 有 bracketed paste（paste_session 進行中）時，續接貼上內容；遇到 ESC[201~ 則
///   完成貼上，並將 `before`（200~ 前的一般文字）、折疊後的貼上內容與 `after`
///   （201~ 後的文字）合併為 **單一輸入單元**，不拆成多次 `agent.run`
///   （FR-201-02，AC-201-03）。
/// - 遇到 ESC[200~ 時開始新貼上；200~ 前的文字暫存於 paste_session，與貼上內容
///   合併後再產出。
/// - 無 bracketed paste：整行視為一般輸入；同一批資料塊內含 ≥2 個換行者視為
///   一次貼上，交由 fold_paste 決定是否折疊（AC-201-05）。
fn process_stdin_line(
    raw: &str,
    paste_session: &mut Option<(String, String)>,
    paste_state: &mut PasteState,
    inputs: &mut Vec<String>,
) {
    if let Some((before, buf)) = paste_session.as_mut() {
        // 續接跨多次 read_line 的 bracketed paste 內容。
        buf.push_str(raw);
        if let Some(pos) = buf.find(BRACKETED_PASTE_END) {
            let (before, buf) = paste_session.take().unwrap();
            complete_bracketed(before, &buf, paste_state, inputs);
        }
        // 尚未遇到 201~：繼續累積，本次不產出輸入單元。
        return;
    }

    if let Some(pos) = raw.find(BRACKETED_PASTE_START) {
        let before = &raw[..pos];
        let rest = &raw[pos + BRACKETED_PASTE_START.len()..];
        if let Some(end) = rest.find(BRACKETED_PASTE_END) {
            // 整個貼上在同一次 read_line 內完成：before + 貼上 + after 合併為單一提交。
            let paste_text = rest[..end].to_string();
            let after = rest[end + BRACKETED_PASTE_END.len()..].to_string();
            inputs.push(before.to_string() + &fold_paste(paste_state, &paste_text) + &after);
        } else {
            let mut rest = rest.to_string();
            // 一次性寫入時 ESC[201~ 可能尚未到達 pty slave；立即非阻塞重試一次，
            // 避免貼上結束標記遺失而導致多行貼上被逐行提交（REQ-201 AC-201-01）。
            if let Some(extra) = try_read_stdin_line() {
                rest.push_str(&extra);
            }
            if rest.contains(BRACKETED_PASTE_END) {
                complete_bracketed(before.to_string(), &rest, paste_state, inputs);
            } else {
                *paste_session = Some((before.to_string(), rest));
            }
        }
        return;
    }

    // 無 bracketed paste：同一批 stdin 資料塊內含 ≥2 個換行視為一次貼上，不拆分提交。
    // 終端 ECHO 會把剛讀取的第一行寫回 pty master；若緩衝區開頭是同一行的連續重複，
    // 合併為一行，避免單行輸入（如 /exit）被回聲重複後誤判為多行貼上而不予提交。
    let raw = collapse_echo_duplicate(raw);
    if raw.chars().filter(|&c| c == '\n').count() >= 2 {
        let folded = fold_paste(paste_state, &raw);
        // 超過閾值的貼上折疊為佔位符：於輸入框顯示 `[Pasted text #N +M lines]`
        //（REQ-201 FR-201-01／AC-201-01／AC-201-05）。
        if is_oversized(&raw) {
            println!("{folded}");
            let _ = io::stdout().flush();
        }
        inputs.push(folded);
    } else {
        inputs.push(raw.to_string());
    }
}

/// 終端 ECHO 會將剛由 `read_line` 讀取的行重複寫回 pty master。
/// 若緩衝區開頭是同一行的連續重複，移除重複一份（僅影響非 bracketed 貼上啟示法）。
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
            eprintln!("ommd: {msg}");
        }
        return;
    }
    let probe = AnthropicModel::new(
        settings.model_endpoint_or_default(),
        settings.model_api_key(),
        current_model.clone(),
    );
    match probe.list_models().await {
        Ok(models) => {
            if requested.is_empty() {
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
                                println!("* {}", m);
                            } else {
                                println!("  {}", m);
                            }
                        }
                    }
                }
            } else if models.iter().any(|m| m == requested) {
                *current_model = requested.to_string();
                agent.lock().unwrap().model = Arc::new(build_model(&settings, Some(requested)));
                println!("Model switched to {}", requested);
            } else {
                // requested passed the policy gate above, so the
                // failure is "not at this endpoint", not a policy deny.
                eprintln!(
                    "ommd: model '{}' is not available at this endpoint. Available models:",
                    requested
                );
                let visible: Vec<&String> = models
                    .iter()
                    .filter(|m| settings.model_allowed(m))
                    .collect();
                if visible.is_empty() {
                    eprintln!("  (no allowed models at this endpoint)");
                } else {
                    for m in visible {
                        eprintln!("  {}", m);
                    }
                }
            }
        }
        Err(e) => eprintln!("ommd: {}", e),
    }
}
