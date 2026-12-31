use crate::*;
pub(crate) use commands::dispatch::run_command;
use crate::session_helpers::*;
use oh_my_moda_agent::model_access;
use oh_my_moda_agent::session_task::{
    task_compatible, task_from_cwd, validate_task_correspondence,
};
use std::path::Path;
use uuid::Uuid;

/// SA-103: `--cloud` 建立或附加會話；失敗印明確錯誤並以非 0 結束。
fn resolve_cloud_or_exit(cloud_arg: &str) -> Uuid {
    use oh_my_moda_cli::cloud_session::{parse_cloud_arg, resolve_cloud_session, CloudTarget};
    let target = parse_cloud_arg(cloud_arg).unwrap_or_else(|e| {
        eprintln!("Error: {}", e.message);
        std::process::exit(e.exit_code);
    });
    match &target {
        CloudTarget::New(desc) => eprintln!("Cloud 功能: 正在建立新雲端會話，說明: {}", desc),
        CloudTarget::AttachId(id) => eprintln!("Cloud 功能: 正在透過 session ID 附加至雲端會話: {}", id),
        CloudTarget::AttachUrl { url, .. } => eprintln!("Cloud 功能: 正在透過 URL 附加至雲端會話: {}", url),
    }
    match resolve_cloud_session(&SessionStore::with_default_dir(), cloud_arg) {
        Ok(session) => {
            let how = if session.created { "created" } else { "loaded" };
            eprintln!("Session: {} ({} for cloud)", session.id, how);
            session.id
        }
        Err(e) => {
            eprintln!("Error: {}", e.message);
            std::process::exit(e.exit_code);
        }
    }
}

/// REQ-051 FR-051-02：safe mode 下不讀取 --mcp-config 與各層 `.mcp.json`，回傳空允許清單。
fn resolve_mcp_config_or_empty(args: &Args) -> McpConfig {
    if args.safe_mode { McpConfig::empty() } else { resolve_mcp_config(&args) }
}

/// REQ-061 (FR-061-03): persist the original session's transcript into the
/// forked session's history file and return the entries.
/// `attach_history` reads the persisted JSONL file when the agent starts, so
/// the copied entries must exist on disk; the recorder's in-memory buffer is
/// not shared with the agent and is dropped after the fork block.
fn fork_copy_history(
    store: &SessionStore,
    original_id: &Uuid,
    new_id: &Uuid,
) -> Vec<oh_my_moda_agent::history::HistoryEntry> {
    let original_path = store.messages_path(original_id);
    let new_path = store.messages_path(new_id);
    // REQ-310 FR-310-28：原樣複製（含 compact_boundary／compact_summary 兩行），分支不會回到壓縮前。
    if let Err(e) = oh_my_moda_agent::history::copy_conversation_lines(&original_path, &new_path) {
        eprintln!("Warning: could not copy session history {}: {}", original_path.display(), e);
    }
    oh_my_moda_agent::history::read_active_history(&new_path).map(|a| a.entries).unwrap_or_default()
}

/// REQ-061 / FR-061-02..03: `--fork-session` 與 `--resume <id|name>` / `--continue`
/// 併用時，建立新的 session ID，將原會話歷史完整複製到新會話，原會話維持不變，
/// 並回傳新 session ID。
fn fork_session(store: &SessionStore, original_id: Uuid, task_override: Option<&str>) -> Uuid {
    let new_id = Uuid::new_v4();
    let original_path = store.messages_path(&original_id);
    let new_path = store.messages_path(&new_id);
    let entries = fork_copy_history(store, &original_id, &new_id);

    // Create new session record using SessionRecord from cli_session_store
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let cwd = std::env::current_dir()
        .ok()
        .map(|p| p.to_string_lossy().into_owned());
    let cwd_task = cwd.as_deref().and_then(|c| task_from_cwd(Path::new(c)));
    let task = task_override.or(cwd_task.as_deref()).map(|t| t.to_string());
    // B.8：fork_session 的 agent 沿用原會話的值（OQ-6）。
    let original_record = store.load_existing(&original_id).ok().flatten();
    let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
        id: new_id.to_string(),
        created_unix: now,
        last_used_unix: now,
        runs: 1,
        pr: None,
        name: None,
        cwd,
        task,
        agent: original_record.as_ref().and_then(|r| r.agent.clone()),
        agent_prompt: original_record.as_ref().and_then(|r| r.agent_prompt.clone()),
        agent_model: original_record.as_ref().and_then(|r| r.agent_model.clone()),
        todos: None,
    };
    let serialized = serde_json::to_string_pretty(&new_record)
        .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)));
    match serialized {
        Ok(s) => {
            let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
            let path = dir.join(format!("{}.json", new_id));
            match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                Ok(_) => {}
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        },
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    // Write copied history to new session's history file
    let _history_recorder = oh_my_moda_agent::history::HistoryRecorder::open(new_path, entries);
    // Also create history recorder for original session to ensure history is written
    let _original_recorder = oh_my_moda_agent::history::HistoryRecorder::open(original_path, Vec::new());

    eprintln!("Forked session: {} -> {}", original_id, new_id);
    new_id
}

// D-026：session/task 對應驗證的輔助函式，避免將 inline 驗證邏輯寫進 async_main 導致單一函式過長。

/// 既有 session 的 task 與目前工作目錄不符時拒絕復用（fail-closed）。
fn require_task_match(record: &oh_my_moda_agent::cli_session_store::SessionRecord) {
    if let Err(msg) = validate_task_correspondence(
        &record.task,
        &task_from_cwd(&std::env::current_dir().unwrap_or_default()),
    ) {
        eprintln!("Error: {msg}");
        std::process::exit(2);
    }
}

/// --resume <name> 僅挑選與目前工作目錄 task 相容的同名 session（fail-closed）。
fn filter_task_compatible_sessions(
    hits: Vec<oh_my_moda_agent::cli_session_store::SessionRecord>,
) -> Vec<oh_my_moda_agent::cli_session_store::SessionRecord> {
    let current_task = task_from_cwd(&std::env::current_dir().unwrap_or_default());
    hits.into_iter()
        .filter(|h| task_compatible(&h.task, &current_task))
        .collect()
}

/// --resume <raw> 的候選：先依名稱查；無命中時改以 `ommd rm` 顯示的背景會話短 ID 查對話（AC-062-04）。
fn resume_candidates(
    store: &SessionStore,
    raw: &str,
) -> Vec<oh_my_moda_agent::cli_session_store::SessionRecord> {
    let hits = filter_task_compatible_sessions(store.find_by_name(raw));
    if !hits.is_empty() {
        return hits;
    }
    let conversation = commands::background::BackgroundSessionStore::with_default_dir()
        .conversation_for_short_id(raw);
    match conversation.and_then(|c| store.load_existing(&c).ok().flatten()) {
        Some(rec) => filter_task_compatible_sessions(vec![rec]),
        None => Vec::new(),
    }
}

/// --session-id 優先於 --continue／--resume：併用時印提示，不阻塞。
fn session_id_precedence_notes(args: &Args) {
    if args.continue_session {
        eprintln!("Note: --session-id takes precedence over --continue");
    }
    if args.resume.is_some() {
        eprintln!("Note: --session-id takes precedence over --resume");
    }
}

/// --task 將會話綁定到指派的任務 ID，覆寫 cwd 推導的 task；回傳記錄是否有異動。
fn bind_session_task(record: &mut oh_my_moda_agent::cli_session_store::SessionRecord, task: Option<&str>) -> bool {
    let mut modified = false;
    if let Some(task) = task {
        if record.task.as_deref() != Some(task) {
            record.task = Some(task.to_string());
            modified = true;
        }
    }
    modified
}

/// 會話記錄有異動或為新建會話時，序列化並原子寫回 session store；寫入失敗則 exit 1。
fn persist_session_record(record: &oh_my_moda_agent::cli_session_store::SessionRecord, modified: bool, created: bool) {
    if !modified && !created {
        return;
    }
    let serialized = serde_json::to_string_pretty(record)
        .map_err(|e| SessionError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)));
    match serialized {
        Ok(s) => {
            let dir = SessionStore::default_dir();
            let path = dir.join(format!("{}.json", record.id));
            // 第一個會話時目錄還不存在；權限 0700。
            let written = oh_my_moda_config::env::ensure_dir_700(&dir).map_err(SessionError::Io).and_then(|()| atomic_write(&path, &s));
            if let Err(e) = written {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

/// D-046: 唯讀載入會話並先驗證 task（fail-closed）；不通過則 exit 2，
/// session 檔內容不變。通過後才標記為使用過（runs +1、last_used_unix 更新）
/// 並回傳標記後的記錄。
fn load_checked_and_mark_used(
    store: &SessionStore,
    id: &Uuid,
) -> oh_my_moda_agent::cli_session_store::SessionRecord {
    match store.read_existing(id) {
        Ok(Some(rec)) => {
            require_task_match(&rec); // 寫入前先檢查 task
            match store.load_existing(id) { // 現在才標記使用過
                Ok(Some(marked)) => marked,
                Ok(None) => {
                    eprintln!("Error: session not found: {}", id);
                    std::process::exit(1);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Ok(None) => {
            eprintln!("Error: session not found: {}", id);
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

/// 將 --name 與 --pr 套用到 session record（--pr 不合法則 exit 2），
/// 回傳 record 是否異動。供 async_main 各 session 解析路徑複用。
fn apply_name_and_pr(
    record: &mut oh_my_moda_agent::cli_session_store::SessionRecord,
    args: &Args,
    mut modified: bool,
) -> bool {
    if let Some(name) = &args.name {
        if record.name != Some(name.clone()) {
            record.name = Some(name.clone());
            modified = true;
        }
        // Set terminal title to session name
        print!("\x1b]0;{}\x1b\\", name);
        let _ = io::stdout().flush();
    }
    if let Some(pr_raw) = args.pr.as_deref() {
        match SessionStore::normalize_pr(pr_raw) {
            Ok(canonical) => {
                record.pr = Some(canonical);
                modified = true;
            }
            Err(_) => {
                eprintln!("Error: invalid PR identifier '{}' (expected a PR number like 123, or a URL like https://github.com/<owner>/<repo>/pull/123)", pr_raw);
                std::process::exit(2);
            }
        }
    }
    modified
}

/// --remote-control 以 prefix 產生 session suffix（純邏輯，與 async_main 分離）。
fn remote_control_suffix(args: &Args, session_name: &str) -> String {
    let prefix_in_use = args.name.is_none()
        && session_name == "default"
        && args.remote_control_session_name_prefix.is_some();
    if !prefix_in_use {
        return String::new();
    }
    let prefix = args.remote_control_session_name_prefix.as_deref().unwrap();
    if let Err(e) = validate_prefix(prefix) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_else(|_| std::time::Duration::from_secs(0))
        .as_secs();
    let random_suffix = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
    format!("{timestamp}-{random_suffix}")
}

pub(crate) async fn async_main(mut args: Args) {
    // Initialize tracing based on verbose flag
    if args.verbose {
        tracing_subscriber::fmt().with_writer(std::io::stderr).with_max_level(tracing::Level::TRACE).init();
        tracing::trace!("Verbose mode enabled");
    } else {
        tracing_subscriber::fmt().with_writer(std::io::stderr).with_max_level(tracing::Level::INFO).init();
        tracing::trace!("Verbose mode disabled");
    }
    // BOOT-1b: --list-models fetches the endpoint's model list and exits.
    if args.list_models {
        let settings = load_cli_settings(&args, args.permission_prompts); // D-057
        endpoint_trust::exit_if_blocked(&settings); let client = model_access::anthropic_or_setup_token(&settings, settings.model_name());
        match client.list_models().await {
            Ok(models) => {
                for m in models {
                    println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&m));
                }
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&e.to_string()));
                std::process::exit(1);
            }
        }
    }
    // BOOT-1b: an explicit --model must exist in the endpoint's model list.
    if let Some(requested) = args.model.as_deref() {
        let settings = load_cli_settings(&args, args.permission_prompts); // D-057
        // REQ-175 FR-175-08(a)：--model 不合規 → 拒絕啟動（fail-closed）。
        if !settings.model_allowed(requested) {
            if let Some(msg) = settings.model_reject_message(requested) {
                eprintln!("ommd: {msg}");
            }
            std::process::exit(1);
        }
        validate_model_override(&settings, requested).await;
    }
    prepare_session_options(&mut args);

    // Handle device code flow authentication (SA-205)
    if args.device_code_flow {
        let settings = load_cli_settings(&args, args.permission_prompts); // D-057

        // Import required modules for device code flow
        use oh_my_moda_agent::device_code_flow::DeviceCodeFlowHandler;

        // Create and run device code flow handler
        let handler = DeviceCodeFlowHandler::new(Arc::new(settings));
        match handler.run().await {
            Ok(_) => {
                // Device code flow completed successfully
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("ommd: Device code flow failed: {}", e);
                std::process::exit(1);
            }
        }
    }

    // REQ-047 & REQ-048: remote control server with session name prefix support.
    if let Some(session_name) = args.remote_control.clone() {
        let authorized_keys = load_authorized_keys();
        if authorized_keys.is_empty() {
            eprintln!("Error: --remote-control requires authorized keys. Set OMMD_REMOTE_KEYS (comma-separated) or ~/.config/ommd/remote-authorized-keys (one key per line).");
            std::process::exit(1);
        }
        endpoint_trust::check_remote_control(); setup::sandbox_notice::start_remote_control(); let bind_addr: std::net::SocketAddr = oh_my_moda_config::env::lookup_env("OMMD_REMOTE_BIND")
            .unwrap_or_else(|| "127.0.0.1:15001".to_string())
            .parse()
            .unwrap_or_else(|e| {
                eprintln!("Error: invalid OMMD_REMOTE_BIND: {}", e);
                std::process::exit(1);
            });

        // FR-056-04: resolve the final session name.
        // Precedence: explicit --remote-control NAME > --name > prefix+suffix > "default".
        // Prefix is validated and its suffix generated only when the prefix branch is used.
        let suffix = remote_control_suffix(&args, &session_name);
        let final_session_name = resolve_remote_session_name(
            Some(session_name.as_str()),
            args.name.as_deref(),
            args.remote_control_session_name_prefix.as_deref(),
            &suffix,
        );

        let log_name = final_session_name.clone();
        match RemoteControlServer::new(bind_addr, authorized_keys, final_session_name, remote_control::HostTools::from_args(&args)).await {
            Ok(server) => {
                println!("Remote control server listening on {} (session: {})", bind_addr, log_name);
                if let Err(e) = server.run().await {
                    eprintln!("Remote control server error: {}", e);
                    std::process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("Error: {:#}", e);
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(addr) = args.remote_control_client.as_deref() { // REQ-208
        let addr = oh_my_moda_cli::remote_client_addr::normalize_remote_addr(addr).unwrap_or_else(|e| {
            eprintln!("Error: --remote-control-client: {}", e);
            std::process::exit(2);
        });
        let initial = (!args.prompt.is_empty()).then(|| args.prompt.join(" "));
        let client = RemoteControlClient::new(addr);
        if let Err(e) = client.connect(initial, args.print).await {
            eprintln!("Remote control client error: {:#}", e);
            std::process::exit(1);
        }
        std::process::exit(0); // 標準輸入的讀取可能還沒結束，不能等它（SA-395）
    }
    // REQ-052 / FR-052-01..04: resolve the MCP allow-list once per invocation.
    // Fatal on an unreadable/invalid --mcp-config (explicit error, non-zero exit).
    let mcp_config = resolve_mcp_config_or_empty(&args);

    // Validate --fork-session usage (FR-061-01, FR-061-04)
    if args.fork_session && !args.resume.is_some() && !args.continue_session {
        eprintln!("Warning: --fork-session has no effect without --resume or --continue");
        // Don't exit, just ignore the fork_session flag as per requirement
    }

    // REQ-057 / FR-042-02..04: with --no-session-persistence the session store
    // is never read or written; no record is created, loaded, or updated, so
    // the session is unrecoverable after exit.
    // REQ-010: session resolution precedence: --session-id > --continue / --resume > --name.
    let mut resolved_session: Option<Uuid> = None;
    if args.no_session_persistence {
        if args.session_id.is_some() {
            eprintln!("Note: --no-session-persistence is set; --session-id will not load or save any session");
        }
        if args.continue_session {
            eprintln!("Note: --no-session-persistence is set; --continue will not load or save any session");
        }
        if args.resume.is_some() {
            eprintln!("Note: --no-session-persistence is set; --resume will not load or save any session");
        }
    } else if let Some(raw) = args.session_id.as_deref() {
        session_id_precedence_notes(&args);
        match SessionStore::parse_id(raw) {
            Ok(id) => {
                let store = SessionStore::with_default_dir();
                // D-046: 先唯讀載入會話、檢查 task，通過後才更新 runs／last_used_unix，
                // 避免被拒絕的會話留下「最近使用」的錯誤紀錄。
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let (mut record, created) = match store.read_existing(&id) {
                    Ok(Some(rec)) => (rec, false),
                    Ok(None) => {
                        let cwd = std::env::current_dir()
                            .ok()
                            .map(|p| p.to_string_lossy().into_owned());
                        let task = cwd.as_deref().and_then(|c| task_from_cwd(Path::new(c)));
                        (
                            oh_my_moda_agent::cli_session_store::SessionRecord {
                                id: id.to_string(),
                                created_unix: now,
                                last_used_unix: now,
                                runs: 1,
                                pr: None,
                                name: None,
                                cwd,
                                task,
                                agent: None,
                                agent_prompt: None,
                                agent_model: None,
                                todos: None,
                            },
                            true,
                        )
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        std::process::exit(1);
                    }
                };
                let mut modified = bind_session_task(&mut record, args.task.as_deref());
                // 始終驗證 session task 與 cwd 推導的 task 一致（fail-closed），在任何寫入
                // 之前檢查；不通過則 exit 2，session 檔內容不變（D-046）。
                require_task_match(&record);
                // task 通過後，現有會話才標記為使用過（runs +1、last_used_unix 更新）。
                if !created {
                    record.runs = record.runs.saturating_add(1);
                    record.last_used_unix = now;
                    modified = true;
                }
                resolved_session = Some(id);
                modified = apply_name_and_pr(&mut record, &args, modified);
                persist_session_record(&record, modified, created);
                eprintln!("Session: {} ({})", record.id, if created { "created" } else { "loaded" });
                if let Some(_pr_raw) = args.pr.as_deref() {
                    // We already normalized and set record.pr above, so we can just print
                    eprintln!("Session: {} tagged with PR {}", id, record.pr.as_deref().unwrap());
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    } else if args.continue_session {
        // FR-010-10: most recently used session created in the current directory.
        let cwd = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let store = SessionStore::with_default_dir();
        match store.most_recent_for_cwd(&cwd) {
            Some(record) => {
                match Uuid::parse_str(&record.id) {
                    Ok(id) => {
                        let rec = load_checked_and_mark_used(&store, &id);
                        eprintln!("Session: {} (loaded)", rec.id);
                        // REQ-061: --fork-session 與 --resume/--continue 併用時分叉出新 session；原會話維持不變
                        resolved_session = if args.fork_session {
                            Some(fork_session(&store, id, args.task.as_deref()))
                        } else {
                            Some(id)
                        };
                    },
                    Err(_) => {
                        eprintln!("Note: stored session id '{}' is invalid; starting a new session", record.id);
                    }
                }
            }
            None => {
                if args.print {
                    eprintln!("Error: no recent session to continue");
                    std::process::exit(1);
                }
                eprintln!("Note: no recent session to continue; starting a new session");
            }
        }
    } else if let Some(resume_arg) = args.resume.clone() {
        // FR-010-11/12/13 and PM ruling 4: --resume <id|name>; bare --resume opens the picker.
        match resume_arg {
            None => {
                let interactive = !args.print && io::stdin().is_terminal();
                if !interactive {
                    eprintln!("Error: --resume requires a session id or name in non-interactive mode (usage: --resume <id|name>)");
                    std::process::exit(2);
                }
                match pick_session_interactive() {
                    Some(id) => {
                        let store = SessionStore::with_default_dir();
                        let rec = load_checked_and_mark_used(&store, &id);
                        eprintln!("Session: {} (loaded)", rec.id);
                        // REQ-061: --fork-session 與 --resume/--continue 併用時分叉出新 session；原會話維持不變
                        resolved_session = if args.fork_session {
                            Some(fork_session(&store, id, args.task.as_deref()))
                        } else {
                            Some(id)
                        };
                    }
                    None => {
                        eprintln!("Note: resume cancelled; starting a new session");
                    }
                }
            }
            Some(raw) => {
                let raw = raw.trim().to_string();
                if raw.is_empty() {
                    eprintln!("Error: --resume requires a non-empty session id or name");
                    std::process::exit(2);
                }
                let store = SessionStore::with_default_dir();
                match Uuid::parse_str(&raw) {
                    Ok(id) => {
                        let rec = load_checked_and_mark_used(&store, &id);
                        eprintln!("Session: {} (loaded)", rec.id);
                        // REQ-061: --fork-session 與 --resume/--continue 併用時分叉出新 session；原會話維持不變
                        resolved_session = if args.fork_session {
                            Some(fork_session(&store, id, args.task.as_deref()))
                        } else {
                            Some(id)
                        };
                    },
                    Err(_) => {
                        let hits = resume_candidates(&store, &raw);
                        match hits.len() {
                            0 => {
                                eprintln!("Error: invalid session id format (expected UUID or an existing session name): {}", raw);
                                std::process::exit(2);
                            }
                            1 => match Uuid::parse_str(&hits[0].id) {
                                Ok(id) => {
                                    let rec = load_checked_and_mark_used(&store, &id);
                                    eprintln!("Session: {} (loaded)", rec.id);
                                    // REQ-061: --fork-session 與 --resume/--continue 併用時分叉出新 session；原會話維持不變
                                    resolved_session = if args.fork_session {
                                        Some(fork_session(&store, id, args.task.as_deref()))
                                    } else {
                                        Some(id)
                                    };
                                },
                                Err(_) => {
                                    eprintln!("Error: stored session id '{}' is invalid", hits[0].id);
                                    std::process::exit(1);
                                }
                            },
                            _ => {
                                eprintln!("Error: multiple sessions named '{}'; use --resume <id>:", raw);
                                for h in &hits {
                                    let when = oh_my_moda_agent::history::format_unix_utc(h.last_used_unix);
                                    eprintln!("  {}  {}", h.id, when);
                                }
                                std::process::exit(2);
                            }
                        }
                    }
                }
            }
        }
    } else if let Some(name) = args.name.as_deref() {
        // D-022: each named session gets its own UUID (no shared placeholder record).
        resolved_session = create_named_session(name);
    }

    // Handle cloud argument (SA-207)
    if let Some(cloud_arg) = &args.cloud {
        // SA-103: 解析與會話處理在 oh_my_moda_cli::cloud_session；附加只載入既有會話。
        resolved_session = Some(resolve_cloud_or_exit(cloud_arg));
    }

    // Handle teleport argument (SA-053 / REQ-053)：恢復會話並進入傳送模式，
    // 不自行建立佔位 session：目標會話必須已存在。
    match args.teleport.as_ref() {
        Some(Some(target)) => {
            let store = SessionStore::with_default_dir();
            match resolve_teleport_target(&store, target) {
                Ok(id) => {
                    resolved_session = Some(id);
                    eprintln!("Session: {} (已載入)。傳送模式已啟用：目標會話 {}，`/teleport` 可返回或切換會話", id, id);
                }
                Err((exit, msg)) => {
                    eprintln!("Error: {msg}");
                    std::process::exit(exit.code());
                }
            }
        }
        Some(None) => {
            // --teleport 不帶參數：恢復最近使用的會話
            let store = SessionStore::with_default_dir();
            match store.list_sessions().into_iter().next() {
                Some(rec) => match Uuid::parse_str(&rec.id) {
                    Ok(id) => {
                        resolved_session = Some(id);
                        eprintln!("Session: {} (已載入)。傳送模式已啟用：目標會話 {}，`/teleport` 可返回或切換會話", id, id);
                    }
                    Err(_) => {
                        eprintln!("Error: 儲存的會話 id '{}' 無效", rec.id);
                        std::process::exit(1);
                    }
                },
                None => {
                    eprintln!("Error: --teleport：找不到先前的會話，請使用 --teleport <session-id>");
                    std::process::exit(1);
                }
            }
        }
        None => {}
    }

    // 非互動式 stdin 且無 positional prompt：傳送目標會話已載入，無互動可進行，
    // 直接結束（避免 default 路徑的「無 prompt」錯誤）。
    if args.teleport.is_some()
        && resolved_session.is_some()
        && args.prompt.is_empty()
        && !io::stdin().is_terminal()
    {
        let id = resolved_session.unwrap();
        eprintln!("傳送模式中：會話 {} 已載入，以互動式啟動即可繼續。", id);
        std::process::exit(0);
    }

    // Handle --tmux argument (SA-054)
    if args.tmux {
        // Check if tmux is available
        let tmux_status = oh_my_moda_config::env::subprocess::sensitive_command("which")
            .arg("tmux")
            .status()
            .map_err(|e| format!("Failed to check for tmux: {}", e));

        match tmux_status {
            Ok(status) => {
                if status.success() {
                    // tmux is available, create or connect to a session
                    let session_name = "ommd-session";
                    let tmux_cmd = oh_my_moda_config::env::subprocess::sensitive_command("tmux")
                        .args(["new-session", "-A", "-s", session_name])
                        .status()
                        .map_err(|e| format!("Failed to create/connect to tmux session: {}", e));

                    match tmux_cmd {
                        Ok(cmd_status) => {
                            if cmd_status.success() {
                                // Successfully created/connected to tmux session
                                // Continue with normal execution inside tmux
                            } else {
                                eprintln!("Error: Failed to create/connect to tmux session");
                                std::process::exit(1);
                            }
                        }
                        Err(e) => {
                            eprintln!("{}", e);
                            std::process::exit(1);
                        }
                    }
                } else {
                    // tmux is not available, show error or fall back to normal mode
                    eprintln!("Warning: tmux is not available. Falling back to normal mode.");
                    // Continue with normal execution
                }
            }
            Err(e) => {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        }
    }

    run_command(args, mcp_config, resolved_session).await;
}
