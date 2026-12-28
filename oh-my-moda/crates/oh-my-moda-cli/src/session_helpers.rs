use crate::*;
use uuid::Uuid;

/// `TeleportExit::Usage`＝呼叫方式錯誤（exit 2），`Fatal`＝會話不存在／存取失敗（exit 1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TeleportExit {
    Usage,
    Fatal,
}

impl TeleportExit {
    pub(crate) fn code(self) -> i32 {
        match self {
            TeleportExit::Usage => 2,
            TeleportExit::Fatal => 1,
        }
    }
}

/// REQ-053 / SA-053: 解析 `--teleport <target>`。目標為 UUID 時直接比對；
/// 否則視為 session 名稱，要求精確且唯一匹配；不自行建立會話 record。
pub(crate) fn resolve_teleport_target(store: &SessionStore, target: &str) -> Result<Uuid, (TeleportExit, String)> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err((TeleportExit::Usage, "--teleport 要求非空的 session id 或名稱".into()));
    }
    match Uuid::parse_str(trimmed) {
        Ok(id) => match store.load_existing(&id) {
            Ok(Some(_)) => Ok(id),
            Ok(None) => Err((TeleportExit::Fatal, format!("找不到會話: {trimmed}"))),
            Err(e) => Err((TeleportExit::Fatal, format!("讀取 session store 失敗: {e}"))),
        },
        Err(_) => {
            let hits = store.find_by_name(trimmed);
            match hits.len() {
                0 => Err((TeleportExit::Fatal, format!("找不到會話: {trimmed}"))),
                1 => match Uuid::parse_str(&hits[0].id) {
                    Ok(id) => match store.load_existing(&id) {
                        Ok(Some(_)) => Ok(id),
                        _ => Err((TeleportExit::Fatal, format!("找不到會話: {trimmed}"))),
                    },
                    Err(_) => Err((TeleportExit::Fatal, format!(
                        "儲存的會話 id '{}' 無效", hits[0].id
                    ))),
                },
                _ => {
                    let mut msg =
                        format!("多個會話名為 '{trimmed}'；請使用 --teleport <session-id>:");
                    for h in &hits {
                        msg.push_str(&format!("\n  {}", h.id));
                    }
                    Err((TeleportExit::Usage, msg))
                }
            }
        }
    }
}

/// Truncate `s` to at most `max` chars, appending "..." when truncated.
pub(crate) fn truncate_chars(s: &str, max: usize) -> String {
    let mut chars = s.chars();
    let mut out: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        out.push_str("...");
    }
    out
}

/// First user message of a session's history, whitespace-collapsed and truncated.
pub(crate) fn first_user_summary(store: &SessionStore, id: &Uuid) -> String {
    let path = store.messages_path(id);
    let entries = oh_my_moda_agent::history::read_history(&path).unwrap_or_default();
    for e in &entries {
        if let oh_my_moda_agent::history::HistoryEntry::User { text } = e {
            let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
            return truncate_chars(&collapsed, 60);
        }
    }
    String::new()
}

/// Attach a history recorder for `session` to `agent` (REQ-010 injection).
/// Reads the persisted history and seeds the recorder with it.
/// `is_teleport` 為 true（--teleport 啟動路徑）時，同時把傳送狀態寫入 `Agent`：
/// teleport_mode=true，teleport_origin/teleport_current 皆設為載入的會話，
/// 使裸 `/teleport` 能返回啟動時載入的會話（REQ-053 AC-053-01／AC-053-04）。
///
/// `switch_worktree` 決定 worktree 狀態的來源：`/clear` 用 `state::carry` 沿用目前的，
/// 其他情況用 `state::bind` 改用該會話自己的（REQ-189 FR-189-17、21）。
pub(crate) fn attach_history(
    agent: &mut Agent,
    session: Option<Uuid>,
    is_teleport: bool,
    switch_worktree: fn(Option<Uuid>) -> Option<String>,
) {
    oh_my_moda_agent::tool::output_limit::cleanup::install(); // SA-314：啟動時安裝一次
    if let Some(warning) = switch_worktree(session) {
        eprintln!("Warning: {warning}");
    }
    let Some(id) = session else { return };
    let store = SessionStore::with_default_dir();
    let path = store.messages_path(&id);
    let entries = match oh_my_moda_agent::history::read_history(&path) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Warning: could not read session history {}: {}", path.display(), e);
            Vec::new()
        }
    };
    // REQ-091 AC-091-06：以 transcript 最後一筆 goal 事件還原 goal（active 者計時歸零）。
    agent.goal = oh_my_moda_agent::goal::transcript::restore(&path);
    // FR-069-12 (e)：執行中被 `ommd purge` 刪除紀錄檔時，再次寫入會重建。
    let keeper = oh_my_moda_agent::history::session_record::RecordKeeper::new(&store, &id);
    let recorder = oh_my_moda_agent::history::HistoryRecorder::open(path, entries).with_record_keeper(keeper);
    agent.history_recorder = Some(recorder);
    // D-063：todowrite 注入會話 context、bash 子程序匯出 OMMD_SESSION_ID。
    agent.bind_session(SessionStore::default_dir(), &id);
    if is_teleport {
        agent.teleport_mode = true;
        agent.teleport_origin = Some(id);
        agent.teleport_current = Some(id);
    }
}

/// Resolve the session to attach for this invocation.
/// Creates a fresh session when none was resolved and persistence is enabled,
/// so every run is resumable. Returns None when persistence is disabled or
/// session creation fails.
pub(crate) fn ensure_active_session(resolved: Option<Uuid>, no_persistence: bool) -> Option<Uuid> {
    if no_persistence {
        return None;
    }
    let store = SessionStore::with_default_dir();
    match resolved {
        Some(id) => {
            if store.record_exists(&id) {
                return Some(id);
            }
            match store.load_or_create(id) {
                Ok(_) => Some(id),
                Err(e) => {
                    eprintln!("Warning: could not create session {}: {} (continuing without persistence)", id, e);
                    None
                }
            }
        }
        None => {
            let id = Uuid::new_v4();
            match store.load_or_create(id) {
                Ok(_) => Some(id),
                Err(e) => {
                    eprintln!("Warning: could not create session record: {} (continuing without persistence)", e);
                    None
                }
            }
        }
    }
}

/// D-022: store `name` on the existing session record `id` (no-op when unchanged).
pub(crate) fn persist_session_name(store: &SessionStore, id: &Uuid, name: &str) -> Result<(), SessionError> {
    let invalid = |e: serde_json::Error| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e));
    let path = store.record_path(id);
    let raw = std::fs::read_to_string(&path).map_err(SessionError::Io)?;
    let mut record: oh_my_moda_agent::cli_session_store::SessionRecord =
        serde_json::from_str(&raw).map_err(invalid)?;
    if record.name.as_deref() == Some(name) {
        return Ok(());
    }
    record.name = Some(name.to_string());
    atomic_write(&path, &serde_json::to_string_pretty(&record).map_err(invalid)?)
}

/// OQ-6：store `agent`（及其 prompt 與 model）on the existing session record `id` (no-op when unchanged).
pub(crate) fn persist_session_agent(store: &SessionStore, id: &Uuid, agent: &str, agent_prompt: Option<&str>, agent_model: Option<&str>) -> Result<(), SessionError> {
    let invalid = |e: serde_json::Error| SessionError::Io(io::Error::new(io::ErrorKind::InvalidData, e));
    let path = store.record_path(id);
    let raw = std::fs::read_to_string(&path).map_err(SessionError::Io)?;
    let mut record: oh_my_moda_agent::cli_session_store::SessionRecord =
        serde_json::from_str(&raw).map_err(invalid)?;
    if record.agent.as_deref() == Some(agent)
        && record.agent_prompt.as_deref() == agent_prompt
        && record.agent_model.as_deref() == agent_model
    {
        return Ok(());
    }
    record.agent = Some(agent.to_string());
    record.agent_prompt = agent_prompt.map(|s| s.to_string());
    record.agent_model = agent_model.map(|s| s.to_string());
    atomic_write(&path, &serde_json::to_string_pretty(&record).map_err(invalid)?)
}

/// D-022: a named session (`--name` without --session-id/--continue/--resume)
/// gets its own fresh UUID record, so named sessions never overwrite each
/// other's name/cwd/last_used_unix or share a transcript. Records written under
/// the legacy shared placeholder UUID stay readable through the normal store
/// scan (`--resume <name>`, `--continue`, picker). Returns None on I/O failure.
pub(crate) fn create_named_session(name: &str) -> Option<Uuid> {
    let store = SessionStore::with_default_dir();
    let id = Uuid::new_v4();
    match store.load_or_create(id).and_then(|_| persist_session_name(&store, &id, name)) {
        Ok(()) => Some(id),
        Err(e) => {
            eprintln!("Warning: could not create named session: {} (continuing)", e);
            None
        }
    }
}

/// D-022: apply `--name` to the active interactive session and set the terminal title.
pub(crate) fn apply_session_name(active: Option<Uuid>, name: &str) {
    if let Some(id) = active {
        let store = SessionStore::with_default_dir();
        if let Err(e) = persist_session_name(&store, &id, name) {
            eprintln!("Warning: could not persist session name for {}: {} (continuing)", id, e);
        }
    }
    print!("\x1b]0;{}\x1b\\", name);
    let _ = io::stdout().flush();
}

/// Interactive picker for bare `--resume` / `/resume`: lists sessions sorted by
/// recent activity, returns the chosen id, or None when cancelled.
pub(crate) fn pick_session_interactive() -> Option<Uuid> {
    let store = SessionStore::with_default_dir();
    let sessions = store.list_sessions();
    if sessions.is_empty() {
        eprintln!("No saved sessions found.");
        return None;
    }
    const LIMIT: usize = 20;
    println!("Resume which session?");
    for (i, rec) in sessions.iter().take(LIMIT).enumerate() {
        let short: String = rec.id.chars().take(8).collect();
        let when = oh_my_moda_agent::history::format_unix_utc(rec.last_used_unix);
        let summary = match rec.name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
            Some(name) => name.to_string(),
            None => match Uuid::parse_str(&rec.id) {
                Ok(u) => {
                    let s = first_user_summary(&store, &u);
                    if s.is_empty() { "(no messages)".to_string() } else { s }
                }
                Err(_) => "(unknown session)".to_string(),
            },
        };
        // 名稱與首則訊息可能含控制字元或換行；一個 session 固定一行（D-181）。
        let item = format!("{short}  {when}  {}", truncate_chars(&summary, 60));
        println!("{}", oh_my_moda_agent::prompt_text::prompt_line(&format!("  [{}] ", i + 1), &item));
    }
    if sessions.len() > LIMIT {
        println!("  ... and {} more (not shown)", sessions.len() - LIMIT);
    }
    let shown = sessions.len().min(LIMIT);
    let mut attempts = 0;
    loop {
        print!("Enter number (empty to cancel): ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => {
                println!();
                return None;
            }
            Ok(_) => {}
            Err(_) => return None,
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }
        match trimmed.parse::<usize>() {
            Ok(n) if (1..=shown).contains(&n) => {
                return Uuid::parse_str(&sessions[n - 1].id).ok();
            }
            _ => {
                attempts += 1;
                if attempts >= 3 {
                    eprintln!("Invalid selection; aborting resume.");
                    return None;
                }
                eprintln!("Invalid selection; enter a number between 1 and {}.", shown);
            }
        }
    }
}

/// Handle --from-pr: restore the session previously tagged with the given PR identifier.
/// `--from-pr` requires session persistence; exits 2 when --no-session-persistence is set,
/// exit 2 on invalid identifiers, exit 1 when no session is tagged for the PR.
pub(crate) async fn handle_from_pr(args: &Args) {
    let raw = args.from_pr.as_deref().unwrap_or_default().to_string();
    let canonical = match SessionStore::normalize_pr(&raw) {
        Ok(c) => c,
        Err(_) => {
            eprintln!("Error: invalid PR identifier '{}' (expected a PR number like 123, or a URL like https://github.com/<owner>/<repo>/pull/123)", raw);
            std::process::exit(2);
        }
    };
    if args.no_session_persistence {
        eprintln!("Error: --from-pr requires session persistence (--no-session-persistence is set)");
        std::process::exit(2);
    }
    let store = SessionStore::with_default_dir();
    match store.find_by_pr(&canonical) {
        Ok(Some(record)) => {
            let id = match Uuid::parse_str(&record.id) {
                Ok(id) => id,
                Err(e) => {
                    eprintln!("Error: stored session id '{}' is not a valid UUID: {}", record.id, e);
                    std::process::exit(1);
                }
            };
            match store.load_or_create(id) {
                Ok((rec, _created)) => {
                    println!("Restored session: {}", rec.id);
                    if args.print {
                        let text = args.prompt.join(" ");
                        let text = text.trim();
                        if !text.is_empty() {
                            println!("Print output: {}", text);
                        }
                    }
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Ok(None) => {
            eprintln!("Error: No session found for PR identifier: {}", raw);
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

/// FR-056-04: resolve the final remote-control session name.
/// Precedence: (1) explicit `--remote-control NAME` (non "default"), (2) `--name`,
/// (3) `remote_control_session_name_prefix` + caller-generated `suffix`, (4) "default".
/// Note: `default_missing_value = "default"` makes "explicit --remote-control default"
/// indistinguishable from a missing value; `--name` is used as the tie-break.
/// `suffix` is pre-generated by the caller (e.g. "<timestamp>-<rand8>") and is only
/// used in the prefix branch; pass any value otherwise. Pure function.
pub(crate) fn resolve_remote_session_name(
    remote: Option<&str>,
    name: Option<&str>,
    prefix: Option<&str>,
    suffix: &str,
) -> String {
    if let Some(r) = remote {
        if r != "default" {
            return r.to_string();
        }
    }
    if let Some(n) = name {
        return n.to_string();
    }
    match prefix {
        Some(p) => format!("{}{}", p, suffix),
        None => "default".to_string(),
    }
}
