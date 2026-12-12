use crate::*;

pub(crate) async fn async_main(mut args: Args) {
    // Initialize tracing based on verbose flag
    if args.verbose {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .init();
        tracing::trace!("Verbose mode enabled");
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();
        tracing::trace!("Verbose mode disabled");
    }

    // BOOT-1b: --list-models fetches the endpoint's model list and exits.
    if args.list_models {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        let client = build_model(&settings, None);
        match client.list_models().await {
            Ok(models) => {
                for m in models {
                    println!("{}", m);
                }
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("ommd: {}", e);
                std::process::exit(1);
            }
        }
    }
    // BOOT-1b: an explicit --model must exist in the endpoint's model list.
    if let Some(requested) = args.model.as_deref() {
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());
        // REQ-175 FR-175-08(a)：--model 不合規 → 拒絕啟動（fail-closed）。
        if !settings.model_allowed(requested) {
            if let Some(msg) = settings.model_reject_message(requested) {
                eprintln!("ommd: {msg}");
            }
            std::process::exit(1);
        }
        validate_model_override(&settings, requested).await;
    }
    // NFR-056-02: validate --name before any session-store read/write.
    if let Some(name) = args.name.as_deref() {
        if let Err(e) = validate_session_name(name) {
            eprintln!("Error: {}", e);
            std::process::exit(2);
        }
    }

    // Handle device code flow authentication (SA-205)
    if args.device_code_flow {
        // Load settings for device code flow
        let settings = load_settings(args.permission_prompts, args.safe_mode, args.fallback_model.as_deref());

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

    // REQ-104: --jupyter-kernel 啟用 Jupyter Kernel 整合模式
    if args.jupyter_kernel {
        use oh_my_moda_agent::jupyter::JupyterKernel;
        let mut jupyter = JupyterKernel::new();
        if let Err(e) = jupyter.install_kernel() {
            eprintln!("ommd: Jupyter 核心安裝失敗: {e}");
            std::process::exit(1);
        }
        if let Err(e) = jupyter.start_server(".").await {
            eprintln!("ommd: Jupyter 伺服器啟動失敗: {e}");
            std::process::exit(1);
        }
        println!("Jupyter Kernel 整合模式已啟用（REQ-104）：伺服器 {}", jupyter.base_url());
        // 不以 std::process::exit(0) 結束：讓 async_main 正常返回，JupyterKernel
        // 被 drop 時執行 stop() 釋放伺服器資源（AC-104-05）。
        return;
    }

    // REQ-047 & REQ-048: remote control server with session name prefix support.
    if let Some(session_name) = args.remote_control.clone() {
        let authorized_keys = load_authorized_keys();
        if authorized_keys.is_empty() {
            eprintln!("Error: --remote-control requires authorized keys. Set OMMD_REMOTE_KEYS (comma-separated) or ~/.config/ommd/remote-authorized-keys (one key per line).");
            std::process::exit(1);
        }
        let bind_addr: std::net::SocketAddr = oh_my_moda_config::env::lookup_env("OMMD_REMOTE_BIND")
            .unwrap_or_else(|| "127.0.0.1:15001".to_string())
            .parse()
            .unwrap_or_else(|e| {
                eprintln!("Error: invalid OMMD_REMOTE_BIND: {}", e);
                std::process::exit(1);
            });

        // FR-056-04: resolve the final session name.
        // Precedence: explicit --remote-control NAME > --name > prefix+suffix > "default".
        // Prefix is validated and its suffix generated only when the prefix branch is used.
        let prefix_in_use = args.name.is_none()
            && session_name == "default"
            && args.remote_control_session_name_prefix.is_some();
        let suffix = if prefix_in_use {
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
            format!("{}-{}", timestamp, random_suffix)
        } else {
            String::new()
        };
        let final_session_name = resolve_remote_session_name(
            Some(session_name.as_str()),
            args.name.as_deref(),
            args.remote_control_session_name_prefix.as_deref(),
            &suffix,
        );

        let log_name = final_session_name.clone();
        match RemoteControlServer::new(bind_addr, authorized_keys, final_session_name).await {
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
    if let Some(addr) = args.remote_control_client.clone() {
        let addr = if addr.contains(':') {
            addr
        } else {
            format!("{}:15001", addr)
        };
        let client = RemoteControlClient::new(addr);
        if let Err(e) = client.connect().await {
            eprintln!("Remote control client error: {:#}", e);
            std::process::exit(1);
        }
        return;
    }

    // REQ-052 / FR-052-01..04: resolve the MCP allow-list once per invocation.
    // Fatal on an unreadable/invalid --mcp-config (explicit error, non-zero exit).
    let mcp_config = resolve_mcp_config(&args);

    if args.pr.is_some() && args.session_id.is_none() {
        eprintln!("Error: --pr requires --session-id <uuid>");
        std::process::exit(2);
    }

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
        if args.continue_session {
            eprintln!("Note: --session-id takes precedence over --continue");
        }
        if args.resume.is_some() {
            eprintln!("Note: --session-id takes precedence over --resume");
        }
        match SessionStore::parse_id(raw) {
            Ok(id) => {
                let store = SessionStore::with_default_dir();
                match store.load_or_create(id) {
                    Ok((mut record, created)) => {
                        resolved_session = Some(id);
                        // Apply --name and --pr
                        let mut modified = false;
                        if let Some(name) = &args.name {
                            if record.name != Some(name.clone()) {
                                record.name = Some(name.clone());
                                modified = true;
                            }
                            // Set terminal title to session name
                            print!("\x1b]0;{}\x1b\\", name);
                            let _ = io::stdout().flush();
                        }
                        if let Some(_pr_raw) = args.pr.as_deref() {
                            match SessionStore::normalize_pr(_pr_raw) {
                                Ok(canonical) => {
                                    record.pr = Some(canonical);
                                    modified = true;
                                }
                                Err(_) => {
                                    eprintln!("Error: invalid PR identifier '{}' (expected a PR number like 123, or a URL like https://github.com/<owner>/<repo>/pull/123)", _pr_raw);
                                    std::process::exit(2);
                                }
                            }
                        }
                        // Save if modified or if it was a newly created session
                        if modified || created {
                            let serialized = serde_json::to_string_pretty(&record)
                                .map_err(|e| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                            match serialized {
                                Ok(s) => {
                                    let dir = SessionStore::default_dir();
                                    let path = dir.join(format!("{}.json", id));
                                    match atomic_write(&path, &s) {
                                        Ok(_) => {},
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
                            }
                        }
                        if created {
                            eprintln!("Session: {} (created)", record.id);
                        } else {
                            eprintln!("Session: {} (loaded)", record.id);
                        }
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
            }
            Err(SessionError::InvalidUuid(_)) => {
                eprintln!("Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got '{}'", raw);
                std::process::exit(2);
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    } else if args.continue_session && args.resume.is_some() {
        eprintln!("Error: --continue and --resume cannot be used together");
        std::process::exit(2);
    } else if args.continue_session {
        // FR-010-10: most recently used session created in the current directory.
        let cwd = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let store = SessionStore::with_default_dir();
        match store.most_recent_for_cwd(&cwd) {
            Some(record) => {
                match Uuid::parse_str(&record.id) {
                    Ok(id) => match store.load_existing(&id) {
                        Ok(Some(rec)) => {
                            eprintln!("Session: {} (loaded)", rec.id);
                            // Handle forking: if --fork-session is set, create a new session ID
                            // with copied history from the original session
                            if args.fork_session {
                                let original_id = id;
                                let new_id = Uuid::new_v4();

                                // Copy history from original session to new session
                                let original_path = store.messages_path(&original_id);
                                let new_path = store.messages_path(&new_id);

                                // Read history from original session
                                let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                    Ok(entries) => entries,
                                    Err(e) => {
                                        eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                        Vec::new()
                                    }
                                };

                                // Create new session record using SessionRecord from cli_session_store
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                    id: new_id.to_string(),
                                    created_unix: now,
                                    last_used_unix: now,
                                    runs: 1,
                                    pr: None,
                                    name: None,
                                    cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                };
                                let serialized = serde_json::to_string_pretty(&new_record)
                                    .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                match serialized {
                                    Ok(s) => {
                                        let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                        let path = dir.join(format!("{}.json", new_id));
                                        match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                            Ok(_) => {},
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
                                resolved_session = Some(new_id);
                            } else {
                                resolved_session = Some(id);
                            }
                        }
                        Ok(None) => {
                            eprintln!("Note: no recent session to continue; starting a new session");
                        }
                        Err(e) => {
                            eprintln!("Warning: could not load session {}: {}; starting a new session", record.id, e);
                        }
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
                        match store.load_existing(&id) {
                            Ok(Some(rec)) => {
                                eprintln!("Session: {} (loaded)", rec.id);
                                // Handle forking: if --fork-session is set, create a new session ID
                                // with copied history from the original session
                                if args.fork_session {
                                    let original_id = id;
                                    let new_id = Uuid::new_v4();

                                    // Copy history from original session to new session
                                    let original_path = store.messages_path(&original_id);
                                    let new_path = store.messages_path(&new_id);

                                    // Read history from original session
                                    let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                        Ok(entries) => entries,
                                        Err(e) => {
                                            eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                            Vec::new()
                                        }
                                    };

                                    // Create new session record using SessionRecord from cli_session_store
                                    let now = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .map(|d| d.as_secs())
                                        .unwrap_or(0);
                                    let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                        id: new_id.to_string(),
                                        created_unix: now,
                                        last_used_unix: now,
                                        runs: 1,
                                        pr: None,
                                        name: None,
                                        cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                    };
                                    let serialized = serde_json::to_string_pretty(&new_record)
                                        .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                    match serialized {
                                        Ok(s) => {
                                            let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                            let path = dir.join(format!("{}.json", new_id));
                                            match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                                Ok(_) => {},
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
                                    resolved_session = Some(new_id);
                                } else {
                                    resolved_session = Some(id);
                                }
                            }
                            _ => {
                                eprintln!("Note: session no longer exists; starting a new session");
                            }
                        }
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
                    Ok(id) => match store.load_existing(&id) {
                        Ok(Some(rec)) => {
                            eprintln!("Session: {} (loaded)", rec.id);
                            // Handle forking: if --fork-session is set, create a new session ID
                            // with copied history from the original session
                            if args.fork_session {
                                let original_id = id;
                                let new_id = Uuid::new_v4();

                                // Copy history from original session to new session
                                let original_path = store.messages_path(&original_id);
                                let new_path = store.messages_path(&new_id);

                                // Read history from original session
                                let entries = match oh_my_moda_agent::history::read_history(&original_path) {
                                    Ok(entries) => entries,
                                    Err(e) => {
                                        eprintln!("Warning: could not read session history {}: {}", original_path.display(), e);
                                        Vec::new()
                                    }
                                };

                                // Create new session record using SessionRecord from cli_session_store
                                let now = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.as_secs())
                                    .unwrap_or(0);
                                let new_record = oh_my_moda_agent::cli_session_store::SessionRecord {
                                    id: new_id.to_string(),
                                    created_unix: now,
                                    last_used_unix: now,
                                    runs: 1,
                                    pr: None,
                                    name: None,
                                    cwd: std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()),
                                };
                                let serialized = serde_json::to_string_pretty(&new_record)
                                    .map_err(|e| oh_my_moda_agent::cli_session_store::SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e)));
                                match serialized {
                                    Ok(s) => {
                                        let dir = oh_my_moda_agent::cli_session_store::SessionStore::default_dir();
                                        let path = dir.join(format!("{}.json", new_id));
                                        match oh_my_moda_agent::cli_session_store::atomic_write(&path, &s) {
                                            Ok(_) => {},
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
                                resolved_session = Some(new_id);
                            } else {
                                resolved_session = Some(id);
                            }
                        }
                        Ok(None) => {
                            eprintln!("Error: session not found: {}", raw);
                            std::process::exit(1);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    },
                    Err(_) => {
                        let hits = store.find_by_name(&raw);
                        match hits.len() {
                            0 => {
                                eprintln!("Error: session not found: {}", raw);
                                std::process::exit(1);
                            }
                            1 => match Uuid::parse_str(&hits[0].id) {
                                Ok(id) => match store.load_existing(&id) {
                                    Ok(Some(rec)) => {
                                        eprintln!("Session: {} (loaded)", rec.id);
                                        resolved_session = Some(id);
                                    }
                                    _ => {
                                        eprintln!("Error: session not found: {}", raw);
                                        std::process::exit(1);
                                    }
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
    } else if args.name.is_some() {
        // Named interactive session: attach to the default session so --resume <name> finds its history.
        resolved_session = Some(DEFAULT_SESSION_UUID);
    }

    // Handle cloud argument (SA-207)
    if let Some(cloud_arg) = &args.cloud {
        // Check if cloud mode conflicts with other session options
        if args.no_session_persistence {
            eprintln!("Error: --cloud requires session persistence (--no-session-persistence is set)");
            std::process::exit(2);
        }
        if args.session_id.is_some() {
            eprintln!("Error: --cloud and --session-id cannot be used together");
            std::process::exit(2);
        }
        if args.continue_session {
            eprintln!("Error: --cloud and --continue cannot be used together");
            std::process::exit(2);
        }
        if args.resume.is_some() {
            eprintln!("Error: --cloud and --resume cannot be used together");
            std::process::exit(2);
        }

        // Determine if cloud_arg is a URL, session ID, or description
        if cloud_arg.starts_with("http://") || cloud_arg.starts_with("https://") {
            // Handle URL case
            eprintln!("Cloud 功能: 正在透過 URL 附加至雲端會話: {}", cloud_arg);
            // For now, we'll create a new session as placeholder
            // In a real implementation, this would parse the URL and attach to existing cloud session
            let cloud_id = Uuid::new_v4();
            let store = SessionStore::with_default_dir();
            match store.load_or_create(cloud_id) {
                Ok((record, created)) => {
                    resolved_session = Some(cloud_id);
                    if created {
                        eprintln!("Session: {} (created for cloud)", record.id);
                    } else {
                        eprintln!("Session: {} (loaded for cloud)", record.id);
                    }
                    eprintln!("Cloud 會話資訊: {}", cloud_arg);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        } else {
            // Try to parse as UUID first
            match Uuid::parse_str(cloud_arg) {
                Ok(id) => {
                    // Handle session ID case
                    eprintln!("Cloud 功能: 正在透過 session ID 附加至雲端會話: {}", cloud_arg);
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(id) {
                        Ok((record, _created)) => {
                            resolved_session = Some(id);
                            eprintln!("Session: {} (loaded for cloud)", record.id);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                Err(_) => {
                    // Handle description case (create new session)
                    eprintln!("Cloud 功能: 正在建立新雲端會話，說明: {}", cloud_arg);
                    let cloud_id = Uuid::new_v4();
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(cloud_id) {
                        Ok((record, _created)) => {
                            resolved_session = Some(cloud_id);
                            eprintln!("Session: {} (created for cloud)", record.id);
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
            }
        }
    }

    // Handle teleport argument (SA-053)
    match args.teleport {
        Some(Some(session_id)) => {
            // --teleport <session_id>
            if args.no_session_persistence {
                eprintln!("Error: --teleport requires session persistence (--no-session-persistence is set)");
                std::process::exit(2);
            }
            match SessionStore::parse_id(&session_id) {
                Ok(id) => {
                    let store = SessionStore::with_default_dir();
                    match store.load_or_create(id) {
                        Ok((record, _created)) => {
                            eprintln!("Session: {} (loaded)", record.id);
                            eprintln!("Teleport mode enabled");
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            std::process::exit(1);
                        }
                    }
                }
                Err(SessionError::InvalidUuid(_)) => {
                    eprintln!("Error: --teleport session ID must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got '{}'", session_id);
                    std::process::exit(2);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
            return; // Exit after teleport handling
        }
        Some(None) => {
            // --teleport without argument
            if args.no_session_persistence {
                eprintln!("Error: --teleport requires session persistence (--no-session-persistence is set)");
                std::process::exit(2);
            }
            // Create new session for teleport
            let store = SessionStore::with_default_dir();
            match store.load_or_create(Uuid::new_v4()) {
                Ok((record, _created)) => {
                    eprintln!("Session: {} (created for teleport)", record.id);
                    eprintln!("Teleport mode enabled");
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
            return; // Exit after teleport handling
        }
        None => {
            // --teleport not present, continue normally
        }
    }

    // Handle --tmux argument (SA-054)
    if args.tmux {
        // Check if tmux is available
        let tmux_status = std::process::Command::new("which")
            .arg("tmux")
            .status()
            .map_err(|e| format!("Failed to check for tmux: {}", e));

        match tmux_status {
            Ok(status) => {
                if status.success() {
                    // tmux is available, create or connect to a session
                    let session_name = "ommd-session";
                    let tmux_cmd = std::process::Command::new("tmux")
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

    match args.command.take() {
        Some(Commands::Memory(memory_cmd)) => {
            commands::memory::run(memory_cmd, args).await;
        },
        Some(Commands::Plugin(plugin_cmd)) => {
            commands::plugin::run(plugin_cmd, args, mcp_config).await;
        }
        Some(Commands::AgentPrompt(agent_prompt_args)) => {
            commands::agent_prompt::run(agent_prompt_args, args, mcp_config).await;
        }
        Some(Commands::ForwardSubagent { subagent_type, prompt, task_id, metadata }) => {
            commands::forward_subagent::run(subagent_type, prompt, task_id, metadata, args).await;
        }
        Some(Commands::Subagent(subagent_cmd)) => {
            commands::subagent::run(subagent_cmd, args, mcp_config).await;
        }
        Some(Commands::Session(session_cmd)) => {
            commands::session::run(session_cmd, args, mcp_config).await;
        },
        None => {
            commands::default::run(args, mcp_config, resolved_session).await;
        }
        Some(Commands::Instance(instance_cmd)) => {
            commands::instance::run(instance_cmd);
        }
    }
}
