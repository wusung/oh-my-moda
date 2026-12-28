use crate::*;
use crate::commands::background::note_worker_conversation;
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_cli::pricing::{model_cost, ModelUsage};
use oh_my_moda_config::model_pricing::ModelPricing;
use std::sync::Arc;
use serde_json::Value;

mod print_code_review;
mod print_debug;
mod print_output_style;
mod print_permissions;
mod print_prompts;
mod unchecked_action;

/// REQ-071: configure Agent tool for subagent text forwarding in `--print` mode.
fn configure_agent_forwarding(print_agent: &mut Agent, forward: bool) {
    if let Some(tool) = print_agent.tools_mut().get_mut("Agent") {
        let forwarder = Arc::new(move |event: serde_json::Value| {
            println!("{}", event);
        });
        if let Some(agent_tool) = Arc::get_mut(tool) {
            agent_tool.set_forward_subagent_text(forward, Some(forwarder));
        }
    }
}

#[derive(Default)]
struct PrintStats {
    num_turns: u64,
    input_tokens: u64,
    output_tokens: u64,
}

/// 讀取 stdin 並原樣印回 stdout（--replay-user-messages，REQ-049）。
/// 讀取非 UTF-8 時印編碼錯誤並以非零結束碼退出，不誤報「沒有提供 prompt」。
fn read_stdin_replay(buf: &mut String) -> bool {
    match io::stdin().read_to_string(buf) {
        Ok(_) => {
            print!("{}", buf);
            true
        }
        Err(e) => {
            eprintln!("ommd: error: failed to read stdin as UTF-8: {e}");
            std::process::exit(1);
        }
    }
}

pub(crate) async fn run(mut args: Args, mcp_config: McpConfig, resolved_session: Option<Uuid>) {
    resume_without_prompt(&mut args, resolved_session); endpoint_trust::check_session_start(&args); // D-113； D-008: 無 prompt 的非互動續接
    let active_session = ensure_active_session(resolved_session, args.no_session_persistence); // REQ-010: resolve the session to persist this run's history to (created when none requested and persistence is on).
    note_worker_conversation(active_session); // REQ-104: attach resumes this conversation
    // REQ-037: process --file specs before any other work
    if let Err(e) = handle_file_specs_cli(&args).await {
        eprintln!("{e}");
        std::process::exit(1);
    }
    if args.safe_mode && (args.plugin_dir.is_some() || args.plugin_url.is_some()) {
        eprintln!("Safe mode: ignoring --plugin-dir/--plugin-url (plugins are disabled in safe mode)"); // REQ-051 / FR-051-02 / AC-051-02
    }
    // FR-044-01/02/03, NFR-044-02: fail fast on an invalid plugin path (AC-044-03), regardless of code path.
    if !args.safe_mode {
        if let Some(plugin_dir) = args.plugin_dir.as_deref() {
            if let Err(e) = oh_my_moda_agent::plugin::check_loadable(plugin_dir) {
                eprintln!("Error: --plugin-dir: {e}");
                std::process::exit(1);
            }
        }
    }
    // FR-045-01/02/03/04, NFR-045-01/02/03: download the plugin archive
    // once here, fail fast on any error (AC-045-02/03), and hand the
    // validated temp file to the interactive loop for loading.
    let mut downloaded_plugin: Option<tempfile::NamedTempFile> = None;
    if !args.safe_mode {
        if let Some(url) = args.plugin_url.as_deref() {
            match oh_my_moda_agent::plugin::download_plugin_url(url).await {
                Ok(tmp) => {
                    let path = tmp.path().to_string_lossy().into_owned();
                    if let Err(e) = oh_my_moda_agent::plugin::check_loadable(&path) {
                        eprintln!("Error: --plugin-url: {e}");
                        std::process::exit(1);
                    }
                    downloaded_plugin = Some(tmp);
                }
                Err(e) => {
                    eprintln!("Error: --plugin-url: {e}");
                    std::process::exit(1);
                }
            }
        }
    }
    if args.startup_download {
        startup::run_startup_download().await;
    } else if args.from_pr.is_some() {
        // Handle --from-pr
        handle_from_pr(&args).await;
    } else if args.ide {
        // Handle --ide
        if args.print {
            let text = args.prompt.join(" ").trim().to_string();
            if text.is_empty() {
                eprintln!("Error: --ide requires a prompt argument");
                std::process::exit(2);
            }
            handle_ide_mode(text).await;
        } else {
            handle_ide_mode("Hello from IDE mode!".to_string()).await;
        }
    } else if args.print && !args.run {
        let schema = oh_my_moda_cli::json_schema::load_schema(&args.json_schema);
        // REQ-012: --print is non-interactive. The prompt comes from positional
        // args, or from stdin when no positional prompt is given and stdin is
        // not a terminal (`cat prompt.txt | ommd -p`).
        // Handle --replay-user-messages; with a prompt from args, stdin is not needed for the prompt text.
        let mut stdin_input = String::new();
        let mut stdin_consumed = false;
        if args.replay_user_messages {
            // Replay the stdin user message back to stdout (--replay-user-messages, REQ-049).
            stdin_consumed = read_stdin_replay(&mut stdin_input);
        }
        // 將重播的使用者訊息刷新到 stdout：管線下 stdout 是全緩衝，而後續
        // std::process::exit 不會刷新緩衝區，不刷新會導致重播內容遺失
        //（REQ-049 FR-049-02 / AC-049-01）；讀端提前關閉的斷管靜默忽略
        //（NFR-049-02，不因此中斷作業）。
        let _ = io::stdout().flush();
        let mut prompt_text = match print_prompt_text(&args, stdin_consumed, &stdin_input) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("ommd: error: failed to read stdin as UTF-8: {e}");
                std::process::exit(1);
            }
        };
        if prompt_text.is_empty() {
            eprintln!("ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)");
            std::process::exit(2);
        }
        oh_my_moda_cli::json_schema::validate_input(schema.as_ref(), &prompt_text);
        let output_format = args.output_format.as_str();
        if intercept_print_usage(&prompt_text, output_format, &active_session).await { return; }
        let session_id_out = active_session
            .map(|u| u.to_string())
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let stats = std::sync::Arc::new(std::sync::Mutex::new(PrintStats::default()));
        let started = std::time::Instant::now();
        // REQ-043：--print 預設 host（CC 預設）；無 --permission-prompt-tool 時需要核准的呼叫直接拒絕。D-057：-p 套用 --permission-mode。
        let print_settings = print_prompts::apply(load_cli_settings(&args, args.permission_prompts), args.permission_prompt_tool.as_deref(), &mcp_config);
        let mut print_settings = crate::tools::with_tool_rules(print_settings, &args.allowed_tools, &args.disallowed_tools);
        crate::tools::apply_tool_selection(&mut print_settings, &args); // SA-017：工具清單只在此決定一次
        let print_settings = std::sync::Arc::new(print_settings);
        // BOOT-2: wire the tool loop based on effective tools configuration
        let model_name = crate::setup::model_unset::require_print_model(&print_settings, args.model.as_deref()).await; // D-064
        let print_model = std::sync::Arc::new(build_model(&print_settings, Some(&model_name)));
        let mut print_agent = Agent::new(print_model, print_settings.clone()).with_bare(args.bare); if let Some(id) = active_session { print_agent.init_scratchpad(&id); } // REQ-197-01：與逐字稿同 id
        print_debug::handle(&prompt_text); print_output_style::handle(&prompt_text, &print_agent); print_permissions::handle(&prompt_text, &print_agent); // REQ-016 FR-016-06；REQ-075 FR-075-07；REQ-013 FR-013-05
        print_agent.set_forward_subagent_text(args.forward_subagent_text);
        // D-101：`-p`/`--print`（含 stream-json）亦載入 `--plugin-dir`/`--plugin-url`（CC parity）
        load_print_plugins(&mut print_agent, &args, &downloaded_plugin);
        crate::session_plugins::load_installed_plugins(&mut print_agent, args.safe_mode, args.bare); // D-092：已安裝並啟用的外掛
        if !args.safe_mode { load_print_agent_types(&mut print_agent, &args.agents, args.agents_file); }
        // REQ-035：--agent / 設定 `agent` 套用到主會話（-p 與互動模式共用 session_agent）。
        // --agents 定義須先登記（load_print_agent_types），--agent 才能找到代理。
        // OQ-6：--resume 時，--agent 未給且會話紀錄中有存留代理名稱，則自動沿用。
        let stored_agent = if args.agent.is_some() {
            None
        } else {
            active_session.and_then(|id| {
                let store = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                let store = oh_my_moda_agent::cli_session_store::SessionStore::new(store);
                store.load_existing(&id).ok().flatten().and_then(|r| r.agent)
            })
        };
        let (sa, final_model, initial_prompt) = if !args.safe_mode {
            match crate::session_agent::apply_agent_to_session(
                &mut print_agent,
                &print_settings,
                &args.agent,
                &args.model,
                &stored_agent,
            )
            .await
            {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
        } else {
            (None, args.model.clone(), None)
        };
        // OQ-6：會話紀錄存留代理名稱。
        if let Some(ref sa) = sa {
            if let Some(id) = active_session {
                let store = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                let store = oh_my_moda_agent::cli_session_store::SessionStore::new(store);
                if let Err(e) = crate::session_helpers::persist_session_agent(&store, &id, &sa.name) {
                    eprintln!("Warning: could not persist session agent: {e}");
                }
            }
        }
        // initialPrompt：作為第一個 user turn，前置於使用者 prompt（`<initialPrompt>\n\n<prompt>`）。
        if let Some(initial) = &initial_prompt {
            prompt_text = format!("{initial}\n\n{prompt_text}");
        }
        // 最終模型名稱用於 init/event/費用（A.2 第 6 點）。
        let model_name = final_model.unwrap_or_else(|| model_name.clone());
        print_agent.system_prompt_append = args.append_system_prompt.clone(); // REQ-202 FR-202-06／AC-202-03：-p 同樣疊加
        // MCP allow-list already resolved once in async_main (D-052: no second resolve／notice).
        let strict_mcp_config = args.strict_mcp_config;
        crate::tools::register_mcp_tools(&mut print_agent, &*print_settings, &mcp_config, strict_mcp_config, args.restricted).await;
        // 工具過濾（代理 tools/disallowedTools）須在 MCP 與外掛工具全部登記之後（A.2）。
        if let Some(ref sa) = sa {
            oh_my_moda_agent::subagent::session_agent::apply_to_agent(&mut print_agent, sa);
        }
        configure_agent_forwarding(&mut print_agent, args.forward_subagent_text); crate::tools::remove_denied_tools(&mut print_agent); crate::tools::apply_skill_flags(&mut print_agent, &args); // REQ-013；REQ-291
        attach_history(&mut print_agent, active_session, false, oh_my_moda_agent::tool::worktree_access::state::bind);
        if output_format != "text" {
            let stats_sink = std::sync::Arc::clone(&stats);
            let stream_json = output_format == "stream-json";
            print_agent.event_model = Some(model_name.clone());
            print_agent.event_session_id = Some(session_id_out.clone());
            print_agent.event_include_partial_messages = args.include_partial_messages;
            *print_agent.event_sink.lock().unwrap() = Some(Box::new(move |event: serde_json::Value| {
                if event.get("type").and_then(|t| t.as_str()) == Some("assistant") {
                    let mut s = stats_sink.lock().unwrap();
                    s.num_turns += 1;
                    if let Some(usage) = event.pointer("/message/usage") {
                        s.input_tokens += usage.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                        s.output_tokens += usage.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                    }
                }
                if stream_json {
                    println!("{}", event);
                }
            }));
        }
        if output_format == "stream-json" {
            let init = stream_json_init(&session_id_out, &model_name, &print_agent);
            println!("{}", init); oh_my_moda_agent::retry_event::enable(); // D-110
        }
        let make_result = |is_error: bool, subtype: &str, result_text: &str| -> serde_json::Value {
            let duration_ms = started.elapsed().as_millis() as u64;
            let (num_turns, input_tokens, output_tokens) = {
                let s = stats.lock().unwrap();
                (s.num_turns, s.input_tokens, s.output_tokens)
            };
            let total_cost_usd = {
                let (pricing, _warnings) = oh_my_moda_config::model_pricing::load_managed();
                let usage = ModelUsage { input_tokens, output_tokens, ..Default::default() };
                model_cost(&model_name, &usage, &pricing).map(|(c, _)| c).unwrap_or(0.0)
            };
            serde_json::json!({
                "type": "result",
                "subtype": subtype,
                "is_error": is_error,
                "duration_ms": duration_ms,
                "duration_api_ms": duration_ms,
                "num_turns": num_turns,
                "result": result_text,
                "session_id": session_id_out,
                "total_cost_usd": total_cost_usd,
                "usage": {
                    "input_tokens": input_tokens,
                    "output_tokens": output_tokens,
                    "cache_creation_input_tokens": 0,
                    "cache_read_input_tokens": 0,
                },
            })
        };
        let review_output = print_code_review::Output { format: output_format, session_id: &session_id_out, schema: schema.as_ref(), make_result: &make_result };
        print_code_review::handle(&prompt_text, args.disable_slash_commands, &print_agent, review_output).await; // D-138
        match oh_my_moda_cli::turn_interrupt::run_agent_turn(&print_agent, vec![prompt_text], oh_my_moda_cli::turn_interrupt::session_key(active_session), false).await {
            Ok(answer) => {
                oh_my_moda_cli::json_schema::validate_output(schema.as_ref(), &answer);
                unchecked_action::finish(output_format, &answer, &make_result); // REQ-124
            }
            Err(e) => {
                let msg = crate::commands::setup_token::describe_model_error(&e, &print_settings);
                match output_format {
                    "json" | "stream-json" => {
                        let subtype = if msg.contains("maximum iterations") {
                            "error_max_turns"
                        } else {
                            "error_during_execution"
                        };
                        println!("{}", make_result(true, subtype, &msg));
                    }
                    _ => eprintln!("ommd: {}", msg),
                }
                let _ = io::stdout().flush();
                std::process::exit(1);
            }
        }
    } else {
        // Claude Code parity (BOOT-1): bare `ommd` / `ommd "<prompt>"` enters
        // interactive mode. No prompt and stdin not a TTY → exit 2 (avoids hanging scripts).
        // `--interactive` is a deprecated alias for this default behaviour.
        if args.disable_slash_commands {
            crate::workspace_trust::arg_errors::slash_commands_disabled();
        }

        // Handle VS Code Insiders built-in editor mode
        if args.vscode_insiders {
            // Use first positional argument as file path if provided
            let file_path = args.prompt.first().map(|p| std::path::PathBuf::from(p));
            handle_vscode_insiders_mode(file_path).await;
            return;
        }
        let mut stdin_input = String::new(); // --replay-user-messages
        let mut _stdin_consumed = false;
        // If we have a prompt from args, we don't need to read stdin for the prompt text
        let has_prompt_from_args = !args.prompt.join(" ").trim().is_empty();

        if args.replay_user_messages {
            // Replay the stdin user message back to stdout (--replay-user-messages, REQ-049).
            _stdin_consumed = read_stdin_replay(&mut stdin_input);
        }
        let initial_prompt: Option<String> = {
            let joined = args.prompt.join(" ");
            let trimmed = joined.trim();
            if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
        };
        if initial_prompt.is_none() && !args.interactive && !io::stdin().is_terminal() {
            eprintln!("ommd: no prompt given and stdin is not a terminal; run ommd in a terminal for interactive mode, or use --print \"<prompt>\" for non-interactive output");
            std::process::exit(2);
        }
        // Interactive mode with slash-command support (REQ-003/REQ-007).
        // Only touch the session store when --name is given (REQ-056):
        // without --name (and without --session-id), interactive mode must not
        // create or write any session file, matching pre-SA-056 behaviour.
        if args.session_id.is_none() {
            if let Some(name) = args.name.as_deref() {
                // D-022: name the active session (its own UUID), never a shared placeholder.
                apply_session_name(active_session, name);
            }
        }
        let strict_mcp_config = args.strict_mcp_config;
        let is_teleport = args.teleport.is_some();
        interactive_loop(args, downloaded_plugin, mcp_config, strict_mcp_config, initial_prompt, active_session, is_teleport).await;
    }
}

/// D-101：`-p`/`--print`（含 stream-json）亦載入 `--plugin-dir`/`--plugin-url`
///（與 Claude Code 對等）。目錄驗證與封存下載已由 caller 完成（default.rs 前段）；safe mode 直接跳過。
fn load_print_plugins(
    print_agent: &mut Agent,
    args: &Args,
    downloaded_plugin: &Option<tempfile::NamedTempFile>,
) {
    if args.safe_mode {
        return;
    }
    if let Some(plugin_dir) = args.plugin_dir.as_deref() {
        match print_agent.load_plugin_dir(plugin_dir) {
            Ok(n) => eprintln!("Loaded {n} plugin(s) from {plugin_dir}"),
            Err(e) => {
                eprintln!("Error: --plugin-dir {plugin_dir}: {e}");
                std::process::exit(1);
            }
        }
    }
    if let Some(zip) = downloaded_plugin {
        let path = zip.path().to_string_lossy().into_owned();
        let source = args.plugin_url.as_deref().unwrap_or(path.as_str());
        match print_agent.load_plugin_from(&path, source) {
            Ok(n) => eprintln!("Loaded {n} plugin(s) from {source}"),
            Err(e) => {
                eprintln!("Error: --plugin-url {source}: {e}");
                std::process::exit(1);
            }
        }
    }
}

/// `--print` 時的提示詞文字：位置參數優先；無參數且 stdin 非終端時從 stdin 讀取。
/// 已透過 `--replay-user-messages` 讀過的 stdin 直接複用，避免重複讀取（REQ-049）。
/// stdin 非 UTF-8 時回傳錯誤，由 caller 印出編碼錯誤並以非零結束碼退出，
/// 不誤報「沒有提供 prompt」。
fn print_prompt_text(args: &Args, stdin_consumed: bool, stdin_input: &str) -> Result<String, io::Error> {
    let joined = args.prompt.join(" ").trim().to_string();
    if !joined.is_empty() {
        return Ok(joined);
    }
    if !io::stdin().is_terminal() {
        if stdin_consumed {
            return Ok(stdin_input.trim().to_string());
        }
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        return Ok(buf.trim().to_string());
    }
    Ok(String::new())
}

/// 非互動 `-p` 下的 `/usage`／`/cost`／`/stats`／`/usage-credits` 在本機攔截，
/// 不送模型請求，輸出與互動斜線指令相同（AC-081-05）。
/// 命中則執行並回傳 `true`，否則回傳 `false`。
async fn intercept_print_usage(
    prompt_text: &str,
    output_format: &str,
    active_session: &Option<Uuid>,
) -> bool {
    let input = prompt_text.trim();
    if !endpoint_trust::is_local_print(input, output_format) {
        return false;
    }
    let Some(window) = commands::usage::parse_slash(input) else {
        commands::usage::run_usage_credits(true);
        return true;
    };
    let args = commands::usage::UsageArgs { detail: true, window: Some(window) };
    commands::usage::run(args, active_session.map(|u| u.to_string())).await;
    true
}

/// REQ-037: process `--file` specs before any other work.
async fn handle_file_specs_cli(args: &Args) -> Result<(), String> {
    if args.file.is_empty() {
        return Ok(());
    }
    let settings = load_cli_settings(args, args.permission_prompts); // D-057
    startup::process_file_specs(args.file.clone(), &settings).await.map_err(|e| e.to_string())
}

// REQ-035：`-p` stream-json `system/init` 列出所有已登記代理（內建＋自訂，AC-035-01）。
fn stream_json_init(session_id: &str, model_name: &str, agent: &Agent) -> serde_json::Value {
    serde_json::json!({
        "type": "system",
        "subtype": "init",
        "session_id": session_id,
        "model": model_name,
        "cwd": std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
        "tools": crate::tools::init_tool_names(agent),
        "agents": agent.subagent_manager.agent_type_names(),
        "claude_code_version": ommd_version(),
    })
}

// REQ-213 / FR-213-01: 在 --print 路徑載入自定義代理類型（--agents/--agents-file）。
// --agents-file 的讀檔錯誤與 JSON 解析錯誤須在 stderr 顯示明確錯誤，並使 --print 以非零結束碼退出（AC-213-02／AC-213-03）；不再僅警告後繼續啟動。
fn load_print_agent_types(agent: &mut Agent, agents: &Option<String>, agents_file: bool) {
    if let Some(agents_input) = agents {
        if !oh_my_moda_agent::subagent::definitions::apply_agents_load(
            agent,
            agents_input,
            agents_file,
            false,
        ) {
            std::process::exit(1);
        }
    }
}

/// D-008: `ommd --resume <id>`（或 `--continue`）未給 prompt 且 stdin 非終端時，
/// 不再以「no prompt given」exit 2：
/// - stdin 有內容 → 作為 prompt 改走 `--print`（同 `ommd --resume <id> -p "<stdin>"`）；
/// - stdin 為空 → stdout 印出已續接的 session id 與續接方式，以 0 結束。
/// 只在確實載入既有 session（`resolved_session` 有值）時生效；其他情況維持原流程。
fn resume_without_prompt(args: &mut Args, resolved_session: Option<Uuid>) {
    let resuming = args.continue_session || matches!(args.resume, Some(Some(_)));
    let Some(id) = resolved_session else { return };
    let other_mode = args.print || args.run || args.interactive || args.ide || args.replay_user_messages
        || args.from_pr.is_some() || args.startup_download || args.vscode_insiders;
    if !resuming || other_mode || !args.prompt.join(" ").trim().is_empty() || io::stdin().is_terminal() {
        return;
    }
    let mut buf = String::new();
    match io::stdin().read_to_string(&mut buf) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("ommd: error: failed to read stdin as UTF-8: {e}");
            std::process::exit(1);
        }
    }
    let piped = buf.trim();
    if !piped.is_empty() {
        args.prompt = vec![piped.to_string()];
        args.print = true;
        return;
    }
    println!("Session {id} resumed (non-interactive, no prompt given).");
    println!("Continue it with: ommd --resume {id} --print \"<prompt>\"");
    let _ = io::stdout().flush();
    std::process::exit(0);
}
