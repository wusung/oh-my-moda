use crate::*;
use crate::commands::background::note_worker_conversation;
#[cfg(unix)]
use crate::commands::background::ipc::BgIpc;
#[cfg(unix)]
use crate::commands::background::ipc::{IpcClient, IpcMsg, IpcServer};
#[cfg(unix)]
use crate::commands::background::BackgroundSessionStore;
#[cfg(unix)]
use crate::commands::background::trust::{self, LinkKind};
use oh_my_moda_agent::denials::Denials;
use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use oh_my_moda_agent::tool::{BashTool, Tool};
use oh_my_moda_agent::tool::bash::{sandbox_status, tasks};
use oh_my_moda_agent::tool::mcp::McpRefusals;
use oh_my_moda_config::model_pricing::ModelPricing;
use std::sync::Arc;
use serde_json::Value;
use structured_output::StructuredOutput;

mod compaction_usage;
mod print_budget;
mod print_code_review;
mod print_compact;
mod print_debug;
mod print_failure;
mod print_local;
mod print_output_style;
mod print_prompts;
mod print_skill;
mod print_stream;
mod print_unavailable;
mod session_start;
mod structured_output;
mod turn_report;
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
pub(super) struct PrintStats {
    num_turns: u64,
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
    denials: Denials,
}

impl PrintStats {
    /// 加入一次請求的用量；欄位名稱與 `usage` 物件相同。
    fn add(&mut self, usage: &Value) {
        let tokens = |key: &str| usage.get(key).and_then(Value::as_u64).unwrap_or(0);
        self.input_tokens += tokens("input_tokens");
        self.output_tokens += tokens("output_tokens");
        self.cache_creation_input_tokens += tokens("cache_creation_input_tokens");
        self.cache_read_input_tokens += tokens("cache_read_input_tokens");
    }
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

/// SA-191 point 12：`-p` 為無人值守，套用背景時限分級（bind_session
/// 會從此 bash tool 讀取 unattended/text_prompt）。純文字 prompt 用 10
/// 分鐘（text_prompt=true），stream-json 等用 30 分鐘（text_prompt=false）。
/// 只在 Bash 工具已存在時更換設定，不把 Bash 加回被 --tools 限制移除的情境（lead 督導 C-9）。
fn apply_print_background_tool(
    print_agent: &mut Agent,
    bare: bool,
    active_session: &Option<Uuid>,
    text_prompt: bool,
) {
    if let Some(id) = active_session {
        print_agent.init_scratchpad(&id); // REQ-197-01：與逐字稿同 id
    }
    if print_agent.tools_mut().contains_key("bash") {
        let mut bt = BashTool::new().with_unattended(true).with_text_prompt(text_prompt)
            .with_sandbox_status(sandbox_status(&print_agent.settings));
        if bare {
            bt = bt.with_bare();
        }
        print_agent.tools_mut().insert("bash".to_string(), Arc::new(bt));
    }
}

pub(crate) async fn run(mut args: Args, mcp_config: McpConfig, mcp_refusals: McpRefusals, resolved_session: Option<Uuid>) {
    resume_without_prompt(&mut args, resolved_session);
    endpoint_trust::check_session_start(&args); // D-113； D-008: 無 prompt 的非互動續接
    let structured = StructuredOutput::load(args.json_schema.as_deref().filter(|_| args.print && !args.run)); // 先於建立會話（NFR-019-01）
    let active_session = ensure_active_session(resolved_session, args.no_session_persistence);
    note_worker_conversation(active_session); // REQ-010 / REQ-104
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
        // REQ-012、REQ-031：提示詞是位置參數，加上不是終端的 stdin。
        // `--input-format stream-json` 的訊息由 print_stream 逐則處理，位置參數不使用（FR-031-04）。
        let stream_input = (args.input_format == "stream-json").then(print_stream::start_input);
        let mut prompt_text = if stream_input.is_some() { String::new() } else { read_prompt(&args) };
        if prompt_text.is_empty() && stream_input.is_none() {
            eprintln!("ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)");
            std::process::exit(2);
        }
        let output_format = args.output_format.as_str();
        let session_id_out = active_session
            .map(|u| u.to_string())
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let stats = std::sync::Arc::new(std::sync::Mutex::new(PrintStats::default()));
        let started = std::time::Instant::now();
        let make_result = |is_error: bool, subtype: &str, result_text: &str| -> serde_json::Value {
            structured.decorate(make_print_result(started, &stats, &session_id_out, is_error, subtype, result_text))
        };
        // REQ-043：--print 預設 host（CC 預設）；無 --permission-prompt-tool 時需要核准的呼叫直接拒絕。D-057：-p 套用 --permission-mode。
        let print_settings = print_prompts::apply(load_cli_settings(&args, args.permission_prompts), args.permission_prompt_tool.as_deref(), &mcp_config);
        let mut print_settings = crate::tools::with_tool_rules(print_settings, &args.allowed_tools, &args.disallowed_tools);
        crate::tools::apply_tool_selection(&mut print_settings, &args); // SA-017：工具清單只在此決定一次
        let print_settings = std::sync::Arc::new(print_settings);
        oh_my_moda_agent::run_budget::set_providers(&print_settings);
        // BOOT-2: wire the tool loop based on effective tools configuration
        // 先用 settings 模型建立 agent（可能為空），代理解析後再確定最終模型（OQ-3：--model ＞ 代理 model ＞ 設定）。
        let mut print_agent = Agent::new(build_model(&print_settings, None), print_settings.clone()).with_bare(args.bare);
        if let Some(id) = active_session { print_agent.init_scratchpad(&id); } // REQ-197-01：與逐字稿同 id
        // REQ-296 FR-296-02：text/json 的本機斜線指令在此處理；stream-json 在 print_unavailable 之後。
        // `answers_locally` 只命中 `PrintKind::Local`，`LocalSession`（/context、/mcp）留到 attach_history 之後再處理。
        if output_format != "stream-json" && registry::answers_locally(&prompt_text) {
            print_local::handle(&prompt_text, output_format, args.disable_slash_commands, &print_agent, active_session, &make_result).await;
        }
        apply_print_background_tool(&mut print_agent, args.bare, &active_session, stream_input.is_none());
        print_agent.set_forward_subagent_text(args.forward_subagent_text);
        // D-101：`-p`/`--print`（含 stream-json）亦載入 `--plugin-dir`/`--plugin-url`（CC parity）
        load_print_plugins(&mut print_agent, &args, &downloaded_plugin);
        crate::session_plugins::load_installed_plugins(&mut print_agent, args.safe_mode, args.bare); // D-092：已安裝並啟用的外掛
        if output_format != "stream-json" {
            // 外掛技能已載入，還沒有檢查模型或啟動 MCP：不需要金鑰與模型（NFR-296-01）。
            print_unavailable::handle(&prompt_text, &args, &print_agent, &make_result);
        }
        // REQ-035：--agent / 設定 `agent` 套用到主會話（-p 與互動模式共用 session_agent）。
        let session_agent::ApplyResult { agent: sa, model_name, initial_prompt } =
            crate::session_agent::apply_cli_session_agent(&mut print_agent, &print_settings, &args, &active_session, false).await;
        // initialPrompt 前置於使用者 prompt；--resume 時不再送（OQ-6 point 9）。
        // 保存原文：後面的 LocalSession 指令判斷要用原文，不能用接上 initialPrompt 後的 prompt_text。
        let raw_prompt = prompt_text.clone();
        if let Some(initial) = &initial_prompt {
            prompt_text = format!("{initial}\n\n{prompt_text}");
        }
        let model_name = match model_name {
            m if !m.is_empty() => m,
            _ => {
                // LocalSession 指令（/context、/mcp）不需模型，可在沒有設定模型時完成（NFR-296-01）。
                if !args.disable_slash_commands && registry::is_local_session(&raw_prompt) {
                    // 繼續使用空模型名稱，後續 LocalSession 分支會在本機處理並 exit(0)。
                    String::new()
                } else {
                    eprintln!("{}", oh_my_moda_agent::terminal_text::for_stderr(&crate::setup::model_unset::unset_model_message(&print_settings).await));
                    std::process::exit(1);
                }
            }
        };
        // 確保 agent.model 與最終模型一致（apply_session_agent 可能已設定代理 model）。
        print_agent.model = build_model(&print_settings, Some(&model_name));
        oh_my_moda_agent::run_budget::warn_unpriced(&print_settings, &model_name);
        print_agent.system_prompt_append = args.append_system_prompt.clone(); // REQ-202 FR-202-06／AC-202-03：-p 同樣疊加
        print_agent.system_prompt_replace = args.system_prompt.clone(); // FR-030-01／02：-p 同樣取代
        // MCP allow-list already resolved once in async_main (D-052: no second resolve／notice).
        let strict_mcp_config = args.strict_mcp_config;
        crate::tools::register_mcp_tools(&mut print_agent, &*print_settings, &mcp_config, &mcp_refusals, strict_mcp_config, args.restricted, crate::tools::print_start_mode(&args)).await;
        // 工具過濾（代理 tools/disallowedTools）須在 MCP 與外掛工具全部登記之後（A.2）。
        if let Some(ref sa) = sa {
            oh_my_moda_agent::subagent::session_agent::apply_to_agent(&mut print_agent, sa);
        }
        configure_agent_forwarding(&mut print_agent, args.forward_subagent_text);
        crate::tools::remove_denied_tools(&mut print_agent);
        crate::tools::apply_skill_flags(&mut print_agent, &args); // REQ-013；REQ-291
        structured.register(&mut print_agent); // 在所有工具過濾之後（SA-310）
        attach_history(&mut print_agent, active_session, false, oh_my_moda_agent::tool::worktree_access::state::bind);
        if let Some(input) = stream_input {
            let (args, settings, structured, model, session_id) = (&args, &*print_settings, &structured, model_name.as_str(), session_id_out.as_str());
            let stream = print_stream::Stream { input, args, settings, structured, session: active_session, session_id, model, initial: initial_prompt };
            print_stream::run(stream, print_agent).await;
        }
        setup_print_event_sink(&mut print_agent, &stats, &model_name, &session_id_out, output_format, args.include_partial_messages);
        if output_format == "stream-json" {
            let init = stream_json_init(&session_id_out, &model_name, &print_agent);
            println!("{}", init); oh_my_moda_agent::retry_event::enable(); // D-110
        }
        let review_output = print_code_review::Output { format: output_format, session_id: &session_id_out, make_result: &make_result };
        print_unavailable::handle(&prompt_text, &args, &print_agent, &make_result); // stream-json：在 `system/init` 之後
        // REQ-296 FR-296-02：stream-json 的本機斜線指令在 system/init 之後處理。
        // 用原文（raw_prompt）判斷，避免 initialPrompt 接在前面後認不出 /context 與 /mcp。
        print_local::handle(&raw_prompt, output_format, args.disable_slash_commands, &print_agent, active_session, &make_result).await;
        print_code_review::handle(&prompt_text, args.disable_slash_commands, &print_agent, review_output).await; // D-138
        print_compact::handle(&prompt_text, args.disable_slash_commands, &print_agent, output_format, &session_id_out, &stats, &make_result).await; // REQ-310 FR-310-03
        let compaction_mark = compaction_usage::mark(&print_agent);
        let turn_result = structured_output::run_turns(&mut print_agent, vec![prompt_text], active_session, !args.disable_slash_commands && !args.safe_mode, &structured, |agent| setup_print_event_sink(agent, &stats, &model_name, &session_id_out, output_format, args.include_partial_messages), args.fork_session).await;
        compaction_usage::add_since(&print_agent, compaction_mark, &stats); // REQ-310 裁決 13
        let answered = turn_result.is_ok();
        let failed = turn_report::print(turn_result, output_format, &print_settings, &structured, &make_result);
        if answered {
            tasks::wait_main_background_tasks().await; // SA-191：等 Main 的背景任務結束或到期；失敗時由 atexit 停止
        }
        std::process::exit(i32::from(failed));
    } else {
        // Claude Code parity (BOOT-1): bare `ommd` / `ommd "<prompt>"` enters
        // interactive mode. No prompt and stdin not a TTY → exit 2 (avoids hanging scripts).
        // `--interactive` is a deprecated alias for this default behaviour.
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
        #[cfg(unix)]
        if args.background {
            // 背景工作階段（--bg）：無論有無 prompt，都進入常駐等待，從 IPC 讀取後續輸入（FR-036-11、25）。
            // 初始 prompt（若有）會在 background_run 中先執行，回合結束後進入 idle 等待下一個輸入。
            background_run(args, mcp_config, mcp_refusals, resolved_session).await;
            return;
        }
        if initial_prompt.is_none() {
            if idle_or_exit(&args) {
                return;
            }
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
        interactive_loop(args, downloaded_plugin, mcp_config, &mcp_refusals, strict_mcp_config, initial_prompt, active_session, is_teleport).await;
        tasks::stop_all().await; // SA-191：互動離開停止背景任務
    }
}

/// 沒有 prompt 且無法互動時：背景工作階段回傳 true（空閒，FR-036-07），其他情況報錯並結束。
fn idle_or_exit(args: &Args) -> bool {
    if args.interactive || io::stdin().is_terminal() {
        return false;
    }
    if args.background {
        return true;
    }
    eprintln!("ommd: no prompt given and stdin is not a terminal; run ommd in a terminal for interactive mode, or use --print \"<prompt>\" for non-interactive output");
    std::process::exit(2);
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

/// `--print` 結果 JSON 建構子：以 `started` 計耗時，以 `stats` 讀取 token 與費用。
fn make_print_result(
    started: std::time::Instant,
    stats: &std::sync::Arc<std::sync::Mutex<PrintStats>>,
    session_id_out: &str,
    is_error: bool,
    subtype: &str,
    result_text: &str,
) -> serde_json::Value {
    let duration_ms = started.elapsed().as_millis() as u64;
    let s = stats.lock().unwrap();
    let mut result = serde_json::json!({
        "type": "result",
        "subtype": subtype,
        "is_error": is_error,
        "duration_ms": duration_ms,
        "duration_api_ms": duration_ms,
        "num_turns": s.num_turns,
        "result": result_text,
        "permission_denials": s.denials.list(),
        "session_id": session_id_out,
        "usage": {
            "input_tokens": s.input_tokens,
            "output_tokens": s.output_tokens,
            "cache_creation_input_tokens": s.cache_creation_input_tokens,
            "cache_read_input_tokens": s.cache_read_input_tokens,
        },
    });
    print_budget::add_cost(&mut result);
    result
}

/// `--print` 事件 sink 設定：統計轉送與 stream-json 輸出。
fn setup_print_event_sink(
    print_agent: &mut Agent,
    stats: &std::sync::Arc<std::sync::Mutex<PrintStats>>,
    model_name: &str,
    session_id_out: &str,
    output_format: &str,
    include_partial_messages: bool,
) {
    if output_format == "text" {
        return;
    }
    // stats 的 denials 還沒開始收集時設為 recording()；同一個回合會多次呼叫此函式，
    // 不清掉已收集的內容。每個回合有新的 PrintStats，自然從空的開始。
    {
        let mut s = stats.lock().unwrap();
        if !s.denials.is_recording() {
            s.denials = Denials::recording();
        }
        print_agent.session_rules.denials = s.denials.clone();
    }
    let stats_sink = std::sync::Arc::clone(stats);
    let stream_json = output_format == "stream-json";
    print_agent.event_model = Some(model_name.to_string());
    print_agent.event_session_id = Some(session_id_out.to_string());
    print_agent.event_include_partial_messages = include_partial_messages;
    *print_agent.event_sink.lock().unwrap() = Some(Box::new(move |event: serde_json::Value| {
        if event.get("type").and_then(|t| t.as_str()) == Some("assistant") {
            let mut s = stats_sink.lock().unwrap();
            s.num_turns += 1;
            if let Some(usage) = event.pointer("/message/usage") {
                s.add(usage);
            }
        }
        if stream_json {
            println!("{}", event);
        }
    }));
}

/// `--input-format text` 的提示詞；`--replay-user-messages` 先把 stdin 印回 stdout（REQ-049）。
fn read_prompt(args: &Args) -> String {
    let mut stdin_input = String::new();
    let stdin_consumed = args.replay_user_messages && read_stdin_replay(&mut stdin_input);
    // 後續的 std::process::exit 不會刷新緩衝區；讀端提前關閉時忽略（NFR-049-02）。
    let _ = io::stdout().flush();
    print_prompt_text(args, stdin_consumed, &stdin_input)
}

/// `--print` 的提示詞（REQ-031 FR-031-02）。已由 `--replay-user-messages` 讀過的 stdin 直接使用（REQ-049）。
/// 本機回答的指令不讀 stdin：它略過了端點的信任檢查，不得變成送給模型的訊息。
fn print_prompt_text(args: &Args, stdin_consumed: bool, stdin_input: &str) -> String {
    let joined = args.prompt.join(" ");
    let trimmed = joined.trim();
    // 用原文判斷：斜線前有空白時是一般訊息（FR-296-01）。
    if !args.disable_slash_commands && registry::answers_locally(&joined) {
        return joined.trim_end().to_string();
    }
    // 送出時也要保留斜線前的空白。
    let positional = if trimmed.starts_with('/') { joined.trim_end() } else { trimmed };
    oh_my_moda_cli::piped_prompt::resolve(positional, stdin_consumed.then_some(stdin_input))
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

/// D-008: `ommd --resume <id>`（或 `--continue`）未給 prompt 且 stdin 非終端時，
/// 不再以「no prompt given」exit 2：
/// - stdin 有內容 → 作為 prompt 改走 `--print`（同 `ommd --resume <id> -p "<stdin>"`）；
/// - stdin 為空 → stdout 印出已續接的 session id 與續接方式，以 0 結束。
/// 只在確實載入既有 session（`resolved_session` 有值）時生效；其他情況維持原流程。
fn resume_without_prompt(args: &mut Args, resolved_session: Option<Uuid>) {
    let resuming = args.continue_session || matches!(args.resume, Some(Some(_)));
    let Some(id) = resolved_session else { return };
    let other_mode = args.print || args.run || args.interactive || args.ide || args.replay_user_messages
        || args.startup_download || args.vscode_insiders;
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

/// 背景工作階段常駐模式（--bg，FR-036-11）：建立 agent 與 IPC 伺服器，
/// 從 `attach` 客戶端讀取 prompt 並運行 agent 循環，直到 stdin 關閉。
/// 需要核准時透過 IPC 發送 approval_request 並等待客戶端回答（FR-036-12）。
/// Windows 無 Unix Domain Socket：此分支不編譯（--bg 於 Windows 降為一般流程）。
#[cfg(unix)]
async fn background_run(
    args: Args,
    mcp_config: McpConfig,
    mcp_refusals: McpRefusals,
    resolved_session: Option<Uuid>,
) {
    let active_session = ensure_active_session(resolved_session, args.no_session_persistence);
    note_worker_conversation(active_session);

    // 背景行程的記錄 id 由啟動方透過 OMMD_BG_WORKER 環境變數傳遞（已由 take_link 讀入 LINK，環境變數已移除）。
    let record_id = trust::link(LinkKind::Worker).expect("background session launched without OMMD_BG_WORKER");

    // 建立設定與模型（與 --print 相同，但輸出透過 IPC 而非 stdout）。
    let settings = load_cli_settings(&args, args.permission_prompts);
    let print_settings = print_prompts::apply(settings, args.permission_prompt_tool.as_deref(), &mcp_config);
    let mut print_settings = crate::tools::with_tool_rules(print_settings, &args.allowed_tools, &args.disallowed_tools);
    crate::tools::apply_tool_selection(&mut print_settings, &args);
    let print_settings = std::sync::Arc::new(print_settings);
    oh_my_moda_agent::run_budget::set_providers(&print_settings);

    let model_name = args.model.as_deref().unwrap_or("");
    let model = build_model(&print_settings, Some(model_name));

    // 建立 agent，綁定 IPC 端點（讓 agent loop 在需核准時透過 IPC 等待）。
    let mut agent = Agent::new(model, print_settings.clone()).with_bare(args.bare);
    if let Some(id) = active_session {
        agent.init_scratchpad(&id);
    }

    let (bg_ipc, cmd_tx, evt_tx) = BgIpc::new();
    let bg_ipc_arc = Arc::new(bg_ipc);
    agent.bg_ipc = Some(bg_ipc_arc.clone());

    // 綁定 Unix Domain Socket 並寫入記錄（供 attach 連線）。
    let store = BackgroundSessionStore::with_default_dir();
    let server = IpcServer::bind(&store, &record_id, cmd_tx, evt_tx.subscribe()).expect("bind ipc");
    let ipc_path = server.path().to_string_lossy().into_owned();
    if let Some(mut rec) = store.find(&record_id) {
        rec.ipc_path = Some(ipc_path.clone());
        let _ = store.save(&rec);
    }
    let server_arc = Arc::new(server);
    tokio::spawn(IpcServer::serve(server_arc, evt_tx));

    bg_ipc_arc.status("idle", None);

    // 若有初始 prompt（--bg "<prompt>"），先執行一次，回合結束後退出（session 視為 finished，exited）。
    // 無初始 prompt（--bg 純 idle）則進常駐迴圈，從 IPC 讀取後續輸入（FR-036-11）。
    let initial_prompt: Option<String> = {
        let joined = args.prompt.join(" ");
        let trimmed = joined.trim();
        if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
    };
    match initial_prompt {
        Some(prompt) => {
            bg_ipc_arc.status("running", None);
            let result = agent.run(prompt, None).await;
            match result {
                Ok(answer) => {
                    bg_ipc_arc.output(&format!("{answer}\n"));
                    println!("{answer}"); // supervisor tee 進 session log（FR-036-05）
                    bg_ipc_arc.end(true);
                }
                Err(e) => {
                    bg_ipc_arc.output(&format!("Error: {e:#}\n"));
                    eprintln!("Error: {e:#}");
                    bg_ipc_arc.end(false);
                }
            }
            bg_ipc_arc.status("idle", None);
            return;
        }
        None => {
            // 常駐等待 IPC 輸入（idle mode）。
        }
    }

    // 循環：從 IPC 讀取 prompt，運行 agent，回合結束後回到 idle。
    loop {
        let prompt = {
            let mut rx = bg_ipc_arc.rx.lock().await;
            match rx.recv().await {
                Some(IpcMsg::Prompt { text }) => text,
                Some(_) => continue,
                None => break,
            }
        };

        bg_ipc_arc.status("running", None);
        let result = agent.run(prompt, None).await;
        match result {
            Ok(answer) => {
                bg_ipc_arc.output(&format!("{answer}\n"));
                println!("{answer}"); // supervisor tee 進 session log（FR-036-05）
                bg_ipc_arc.end(true);
            }
            Err(e) => {
                bg_ipc_arc.output(&format!("Error: {e:#}\n"));
                eprintln!("Error: {e:#}");
                bg_ipc_arc.end(false);
            }
        }
        bg_ipc_arc.status("idle", None);
    }
}
