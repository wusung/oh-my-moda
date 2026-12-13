use crate::*;
use crate::paste::{
    BRACKETED_PASTE_END, BRACKETED_PASTE_START, expand_placeholders, fold_paste, strip_zero_width,
    default_cache_dir, PasteState,
};
use std::io;

/// Display welcome message matching Claude Code style
pub(crate) fn display_welcome_screen(current_dir: &str, model_name: &str) {
    // Welcome screen matching Claude Code style exactly
    let welcome = format!(
        "╭────────────────────────────────────────────────────────────╮\n\
         │ Welcome to Claude Code!                                      │\n\
         │ Current directory: {current_dir:<48} │\n\
         │ Model: {model_name:<50} │\n\
         ╰────────────────────────────────────────────────────────────╯",
        current_dir = current_dir,
        model_name = model_name
    );

    print!("{}", welcome);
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
pub(crate) async fn interactive_loop(args: Args, plugin_zip: Option<tempfile::NamedTempFile>, mcp_config: McpConfig, strict_mcp_config: bool, initial_prompt: Option<String>, active_session: Option<Uuid>) {
    // D-018: the TTY line discipline keeps ECHO; typed characters echo per
    // keystroke and erase works (FR-154-04/05 as ruled in D-018). Nothing to
    // restore on exit.
    let mut pretype_gate = render::PretypeGate::new();
    // REQ-037: process --file specs before entering interactive loop

    // Handle VS Code Insiders built-in editor mode
    if args.vscode_insiders {
        // Use first positional argument as file path if provided
        let file_path = args.prompt.first().map(|p| std::path::PathBuf::from(p));
        handle_vscode_insiders_mode(file_path).await;
        return;
    }

    if !args.file.is_empty() {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        if let Err(e) = startup::process_file_specs(args.file.clone(), &settings).await {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
    // Display welcome message matching Claude Code style
    println!("{}", ommd_version());
    println!("Type /help for available commands.");
    io::stdout().flush().unwrap();

    // Get current directory for welcome screen
    let current_dir = env::current_dir()
        .map(|dir| {
            // Try to make the path relative to home directory for cleaner display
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
        .unwrap_or_else(|_| ".".to_string());

    let mut settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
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

    // Display welcome message matching Claude Code style
    display_welcome_screen(&current_dir, &model_name);
    let mut current_model = model_name.clone();
    let initial_model = std::sync::Arc::new(build_model(&settings, Some(&model_name)));
    let mut agent = Agent::new(initial_model, settings.clone());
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
    attach_history(&mut agent, active_session);
    let agent = Arc::new(std::sync::Mutex::new(agent));

    // Initialize SlashCommandHandler
    let subagent_manager = agent.lock().unwrap().subagent_manager.clone();
    let slash_handler = SlashCommandHandler::new(
        agent.lock().unwrap().model.as_ref(),
        load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref()),
        subagent_manager.clone(),
        agent.clone(),
    );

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
    'repl: loop {
        // Show prompt suggestions if enabled
        if agent.lock().unwrap().prompt_suggestions {
            if let Some(suggestions) = agent.lock().unwrap().generate_suggestions("") {
                println!("Suggestions:");
                for (i, suggestion) in suggestions.iter().enumerate() {
                    println!("  {}. {}", i + 1, suggestion);
                }
            }
        }
        // Show session name in prompt if set (TTY only; FR-154-12)
        if render::interactive() {
            match &args.name {
                Some(name) => print!("{}", render::prompt(Some(name))),
                None => print!("{}", render::prompt(None)),
            }
            io::stdout().flush().unwrap();

            // Show bottom bar with permission mode, interrupt instructions, and agent count
            let agent_lock = agent.lock().unwrap();
            let permission_mode = agent_lock.settings.permissions.mode;
            let agent_count = agent_lock.subagent_manager.list_subagents().len();
            render::bottom_bar(permission_mode, agent_count);
        }

        // REQ-201：收集本次讀取產生的輸入單元（bracketed paste 可能跨多次 read_line，
        // 完成後產生一個單元；一般行各自產生一個單元；FR-201-02）。
        let mut inputs: Vec<String> = Vec::new();
        if let Some(q) = pending_prompt.take() {
            // First iteration: deliver the positional prompt as if the user typed it.
            println!("{q}");
            inputs.push(format!("{q}\n"));
        } else {
            let mut raw = String::new();
            match io::stdin().read_line(&mut raw) {
                Ok(0) => {
                    // EOF (Ctrl-D): leave the loop; ECHO was never suspended.
                    restore_bracketed();
                    println!("Goodbye!");
                    break 'repl;
                }
                Err(e) => {
                    // Read error: print message and exit with non-zero code.
                    restore_bracketed();
                    eprintln!("Error reading input: {}", e);
                    std::process::exit(1);
                }
                Ok(_) => {
                    // REQ-201 FR-201-02：無 bracketed paste 的互動 TTY 上，將同一批 stdin
                    // 資料塊內立即可用的多行併入同一個 raw，使「≥2 個換行視為一次貼上」
                    // 的啟示法能成立（AC-201-05）。僅讀立即可用資料，不阻塞；非 TTY
                    // 路徑不併入，行為與現版一致（REQ-012，AC-201-09）。
                    if render::interactive() {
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

            // BOOT-1b: /model lists the endpoint's models (marking the current
            // one) or switches the session model for subsequent requests.
            // REQ-175: listing filters out disallowed models; switching to a
            // disallowed model is rejected and the current model is kept.
            if input == "/model" || input.starts_with("/model ") {
                let requested = input["/model".len()..].trim();
                if !requested.is_empty() && !settings.model_allowed(requested) {
                    if let Some(msg) = settings.model_reject_message(requested) {
                        eprintln!("ommd: {msg}");
                    }
                    continue;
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
                            current_model = requested.to_string();
                            agent.lock().unwrap().model =
                                Arc::new(build_model(&settings, Some(requested)));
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
                                attach_history(&mut agent.lock().unwrap(), Some(id));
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

            // Check for slash command
            if input.starts_with('/') {
                match slash_handler.handle_command(input).await {
                    Ok(output) => println!("{}", output),
                    Err(e) => eprintln!("Error: {}", e),
                }
                // Exit on /exit or /quit
                if input == "/exit" || input == "/quit" {
                    restore_bracketed();
                    break 'repl;
                }
            } else {
                let result = agent.lock().unwrap().run(input.to_string(), None).await;
                match result {
                    Ok(answer) => {
                        render::assistant_begin();
                        println!("{}", answer);
                        render::assistant_end();
                    }
                    Err(e) => eprintln!("ommd: {}", e),
                }
            }
        }
    }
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
    if let Some((before, buf)) = paste_session {
        // 續接跨多次 read_line 的 bracketed paste 內容。
        buf.push_str(raw);
        if let Some(pos) = buf.find(BRACKETED_PASTE_END) {
            let paste_text = buf[..pos].to_string();
            let after = buf[pos + BRACKETED_PASTE_END.len()..].to_string();
            let combined = std::mem::take(before) + &fold_paste(paste_state, &paste_text) + &after;
            *paste_session = None;
            inputs.push(combined);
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
            *paste_session = Some((before.to_string(), rest.to_string()));
        }
        return;
    }

    // 無 bracketed paste：同一批 stdin 資料塊內含 ≥2 個換行視為一次貼上，不拆分提交。
    if raw.chars().filter(|&c| c == '\n').count() >= 2 {
        inputs.push(fold_paste(paste_state, &raw));
    } else {
        inputs.push(raw.to_string());
    }
    None
}
