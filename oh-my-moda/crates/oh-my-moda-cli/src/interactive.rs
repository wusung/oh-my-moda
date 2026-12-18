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
    // stdin 緩衝：跨呼叫保留尚未處理的位元組，供貼上跨多次讀取、多行合併，
    // 與不含換行的 bracketed paste 結束標記 `ESC[201~` 等候（原始位元組層級讀取）。
    let mut stdin_buf: String = String::new();
    let restore_bracketed = || {
        if bracketed_enabled {
            print!("\x1b[?2004l");
            let _ = io::stdout().flush();
        }
    };
    // REQ-201：首個 prompt 印出前探 stdin，區分「預先輸入的多行指令」與「貼上爆發續行」（D-018 / AC-201-05）。
    let _ = stdin_pre_typed();
    // REQ-207 FR-207-04: fixed bottom bar status line, re-printed every turn
    // below the submitted input so it stays at the bottom of the fixed area.
    let mut bottom_status: Option<String>;
    'repl: loop {
        // REQ-092-01/02: automatic recap when idle >= 3 min, >= 3 turns,
        // sessionRecap on, and not yet shown this session (never twice).
        recap.maybe_show(&SessionStore::with_default_dir(), active_session);

        // Show session name in prompt if set (TTY only; FR-154-12)
        bottom_status = repl_bottom_prompt(&agent, args.name.as_deref());

        // REQ-201：讀取下一個輸入單元。bracketed paste 讀取至 ESC[201~ 完成，
        // 並合併為單一輸入單元；一般行依非 bracketed 貼上啟示法（≥3 行合併，
        // 少於 3 行逐行提交）處理（FR-201-02，AC-201-01/05）。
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
            // 將上一輪剩餘的 stdin 資料（從 pending_stdin）併入 buf，
            // 以保留權限提示的預打答案（如 ac200_07 的 `y`）。
            if let Ok(mut pending) = agent.lock().unwrap().pending_stdin.lock() {
                if let Some(data) = pending.take() {
                    stdin_buf.insert_str(0, &data);
                }
            }
            // 讀取 stdin 可用的全部資料並合併貼上。未消費的殘留資料會在
            // 迴圈結束時轉存到 pending_stdin，供權限提示使用。
            let unit = match read_input_units(&mut stdin_buf, &mut paste_state) {
                Ok(Some(u)) => u,
                Ok(None) => {
                    restore_bracketed();
                    println!("Goodbye!");
                    break 'repl;
                }
                Err(e) => {
                    eprintln!("Error reading input: {}", e);
                    std::process::exit(1);
                }
            };
            // 將未消費的 stdin 資料轉存到 pending_stdin，供下一輪 agent.run
            // 權限提示時使用（避免貼上合併搶走預打答案）。
            if !stdin_buf.is_empty() {
                if let Ok(mut pending) = agent.lock().unwrap().pending_stdin.lock() {
                    *pending = Some(std::mem::take(&mut stdin_buf));
                }
            }
            inputs.push(unit);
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
    Some(render::fixed_bottom_status(agents))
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
        }
        Err(e) => eprintln!("ommd: {}", e),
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
/// 非 bracketed 貼上合併的最小行數：資料塊內含 ≥4 個換行時視為一次貼上並合併為
/// 單一輸入單元；少於 4 行則逐行提交。此門檻與 FR-201-01 的折疊門檻（>3 行）
/// 一致，並保護既有互動測試（如 ac200_07 送 `go\ny\n/exit\n` 3 行預打輸入期待
/// 各自提交，D-018 送 `2+3=?\n/exit\n` 2 行預打輸入期待各自提交）。AC-201-05 的
/// 5 行貼上滿足 ≥4 行而合併；≥4 行門檻是對 OQ-3（無 bracketed paste 終端的貼上
/// 啟示法需避免誤判快速連打）的保守取值。
const PASTE_NONBRACKETED_MERGE_MIN: usize = 4;

/// 從 stdin 讀取下一個輸入單元（原始位元組層級）。
///
/// 支援：
/// - bracketed paste（DECSET 2004，`ESC[200~ … ESC[201~`）：讀取至結束標記
///   完成，折疊後合併為單一輸入單元（FR-201-02，AC-201-01/03）。
/// 讀取 stdin 至第一個 `\n`（或 EOF）為止，絕不讀超過一行。這樣可避免從
/// pty 緩衝區搶讀後續行：那些行可能是在 `agent.run` 期間由權限提示
/// (`prompt_permission_force`) 從 stdin 讀取的答案（例如 ac200_07 的 `y`）。
/// 回傳 `true` 讀到一行（含 `\n`），`false` 為 EOF 且未讀到任何位元組。
fn read_one_line_stdin(buf: &mut String) -> io::Result<bool> {
    let mut bytes: Vec<u8> = Vec::new();
    loop {
        let mut byte = [0u8; 1];
        match io::stdin().read(&mut byte) {
            Ok(0) => break, // EOF
            Ok(1) => {
                bytes.push(byte[0]);
                if byte[0] == b'\n' {
                    break;
                }
            }
            Ok(_) => break, // 1-byte 緩衝區不會回傳 >1；防禦性處理
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    if bytes.is_empty() {
        return Ok(false);
    }
    buf.push_str(&String::from_utf8_lossy(&bytes));
    Ok(true)
}

/// 非阻塞排空 stdin 目前可用的全部位元組到 buf。
/// 僅在 `--permission-prompts auto`（agent.run 不會從 stdin 讀權限答案）
/// 時使用，否則會搶走權限提示需要的輸入。
///
/// 在 canonical mode（pty 預設）下，`read()` 僅回傳完整行（以 \n 結尾）。
/// bracketed paste 的結束標記 `ESC[201~` 不含換行，因此在排空完全部完整行後，
/// 若仍偵測到未完成的 bracketed paste，會暫時切換至 non-canonical mode
/// 讀取剩餘位元組，再還原終端設定。
#[cfg(unix)]
fn read_stdin_drain(buf: &mut String) {
    use std::os::fd::AsRawFd;
    let fd = io::stdin().as_raw_fd();
    // Phase 1: 排空所有可用的完整行（canonical mode 可正常讀取）。
    loop {
        let readable = unsafe {
            let mut pfd = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            libc::poll(&mut pfd, 1, 0) > 0 && pfd.revents & libc::POLLIN != 0
        };
        if !readable {
            break;
        }
        let mut chunk = [0u8; 4096];
        match io::stdin().read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => buf.push_str(&String::from_utf8_lossy(&chunk[..n])),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }

    // Phase 2: 若有未完成的 bracketed paste（ESC[200~ 但無 ESC[201~），暫時
    // 切換至 non-canonical mode 讀取剩餘位元組（含無換行的 ESC[201~），再還原。
    if buf.contains(BRACKETED_PASTE_START) && !buf.contains(BRACKETED_PASTE_END) {
        let mut original: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut original) } == 0 {
            let mut raw = original;
            raw.c_lflag &= !libc::ICANON;
            raw.c_cc[libc::VMIN] = 1;
            raw.c_cc[libc::VTIME] = 0;
            let _ = unsafe { libc::tcsetattr(fd, libc::TCSANOW, &raw) };

            loop {
                let readable = unsafe {
                    let mut pfd = libc::pollfd {
                        fd,
                        events: libc::POLLIN,
                        revents: 0,
                    };
                    libc::poll(&mut pfd, 1, 0) > 0 && pfd.revents & libc::POLLIN != 0
                };
                if !readable {
                    break;
                }
                let mut byte = [0u8; 1];
                match io::stdin().read(&mut byte) {
                    Ok(0) => break,
                    Ok(_) => {
                        buf.push_str(&String::from_utf8_lossy(&byte));
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }

/// stdin 緩衝區是否已有可讀資料（不阻塞）。
/// 用於區分「預先輸入的多行指令」（read_line 不會阻塞，各行各自提交）與
/// 「read_line 阻塞後到的貼上爆發」（阻塞後續行已到，續讀併為單一單元）。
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
            }

            let _ = unsafe { libc::tcsetattr(fd, libc::TCSANOW, &original) };
        }
    }
}

#[cfg(not(unix))]
fn read_stdin_drain(_buf: &mut String) {}

/// 從 buf 內擷取下一個完整輸入單元，並從 buf 移除已消費的部分。
/// 若 buf 內尚無完整單元（例如 bracketed paste 尚未見到 ESC[201~），
/// 回傳 `None` 並保留 buf 內容，供下次續讀。
fn extract_input_unit(
    buf: &mut String,
    paste_state: &mut PasteState,
) -> Option<String> {
    // bracketed paste：優先處理 ESC[200~ … ESC[201~（僅在互動 TTY 下會出現）。
    if let Some(start_pos) = buf.find(BRACKETED_PASTE_START) {
        let after_start = &buf[start_pos + BRACKETED_PASTE_START.len()..];
        if let Some(end_rel) = after_start.find(BRACKETED_PASTE_END) {
            let end_pos = start_pos + BRACKETED_PASTE_START.len() + end_rel;
            let before = buf[..start_pos].to_string();
            let paste_text = buf[start_pos + BRACKETED_PASTE_START.len()..end_pos].to_string();
            let after = buf[end_pos + BRACKETED_PASTE_END.len()..].to_string();
            let folded = fold_paste(paste_state, &paste_text);
            // 超過閾值的貼上於輸入框顯示 `[Pasted text #N +M lines]` 佔位符
            //（REQ-201 FR-201-01／AC-201-01），佔位符本身不進模型內容。
            if is_oversized(&paste_text) {
                println!("{folded}");
                let _ = io::stdout().flush();
            }
            let combined = before + &folded + &after;
            *buf = after;
            return Some(combined);
        }
        // ESC[200~ 已出現但 ESC[201~ 尚未到達：需要更多資料，保留 buf。
        return None;
    }

    // 無 bracketed paste：以換行切分。
    let nl = buf.find('\n')?;
    let total_newlines = buf.chars().filter(|&c| c == '\n').count();
    if total_newlines >= PASTE_NONBRACKETED_MERGE_MIN {
        // 多行貼上啟示法：將所有完整行合併為單一輸入單元（AC-201-05）。
        let last_nl = buf.rfind('\n').unwrap();
        let complete = &buf[..=last_nl];
        let rest = buf[last_nl + 1..].to_string();
        let folded = fold_paste(paste_state, complete);
        if is_oversized(complete) {
            println!("{folded}");
            let _ = io::stdout().flush();
        }
        *buf = rest;
        return Some(folded.to_string());
    }

    // 逐行提交：僅消費第一行，其餘留在 buf（保護 D-018 預打輸入，並維持
    // 非 TTY 管道逐行語義；REQ-201 OQ-4）。
    let line = buf[..=nl].to_string();
    let rest = buf[nl + 1..].to_string();
    *buf = rest;
    Some(line)
}

/// 讀取下一個輸入單元。
///
/// 讀取 stdin 可用的全部資料，然後從 buf 內擷取完整輸入單元。
/// 未消費的殘留資料留在 buf 內，由呼叫端（interactive_loop）轉存到
/// agent.pending_stdin，供權限提示使用。這樣可在手動授權模式下仍
/// 合併多行貼上，又不會搶走權限提示的答案（ac200_07）。
fn read_input_units(
    stdin_buf: &mut String,
    paste_state: &mut PasteState,
) -> io::Result<Option<String>> {
    loop {
        // 確保 buf 內至少有一整行（以 \n 結束）或 EOF。
        if !stdin_buf.contains('\n') {
            match read_one_line_stdin(stdin_buf)? {
                true => {}
                false => {
                    if stdin_buf.is_empty() {
                        return Ok(None); // EOF，無更多資料
                    }
                    // EOF 後尚有未以 \n 結尾的片段：視為一行。
                }
            }
        }

        // 自動排空所有可用 stdin，讓多行貼上能被合併。
        read_stdin_drain(stdin_buf);

        // 嘗試從 buf 內擷取完整輸入單元。extract_input_unit 只會在
        // bracketed paste 未完成（ESC[200~ 但無 ESC[201~）時回傳 None；
        // 其他情況皆回傳 Some（單行或合併後的多行）。
        if let Some(unit) = extract_input_unit(stdin_buf, paste_state) {
            return Ok(Some(unit));
        }

        // extract_input_unit 回傳 None：bracketed paste 尚未見到 ESC[201~。
        // 需要讀取更多資料並繼續嘗試。
        if stdin_buf.is_empty() {
            return Ok(None);
        }
        continue;
    }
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
