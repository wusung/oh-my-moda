use crate::*;
use crate::args::Args;
use crate::commands::background::{BackgroundSessionStore, trust};
use oh_my_moda_agent::repo_git;
use oh_my_moda_agent::tool::mcp::{McpRefusals, RefusalReason};
use oh_my_moda_agent::tool::worktree_access::{location, state};
use oh_my_moda_config::settings::layer_merge::project_allow;
use oh_my_moda_agent::plan_mode::PlanModeState;
use oh_my_moda_config::settings::{PermissionMode, resolve_provider};
use oh_my_moda_model::traits::Model;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

pub(crate) mod auto_mode_notice;
pub(crate) mod betas;
pub(crate) mod config_file; // REQ-022：`--config`
pub(crate) mod custom_headers;
pub(crate) mod endpoint_trust; // D-113：未信任專案指定的 endpoint，在送出任何請求前結束
pub(crate) mod gate_notice;
pub(crate) mod model_unset; // D-064：未設定模型時列出可用模型並報錯
pub(crate) mod network_notice; // SA-376：啟動時的代理與 TLS 提示
pub(crate) mod proxy_check; // D-245：代理網址無法解析時，在送出任何請求前結束
pub(crate) mod safe_mode_notice;
pub(crate) mod sandbox_notice;
pub(crate) mod settings_env; // D-145：套用設定檔的 env
pub(crate) mod version_gate; // SA-403：組織限制的版本範圍

/// Copy a directory recursively from `src` to `dst`.
pub(crate) fn copy_dir<P: AsRef<std::path::Path>, Q: AsRef<std::path::Path>>(src: P, dst: Q) -> std::io::Result<()> {
    let src = src.as_ref();
    let dst = dst.as_ref();

    // Create the destination directory if it doesn't exist
    if !dst.exists() {
        std::fs::create_dir_all(dst)?;
    }

    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if ty.is_dir() {
            copy_dir(&src_path, &dst_path)?;
        } else {
            // Copy the file
            std::fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

/// REQ-055 / FR-055-01..04, NFR-055-02/03: create a git worktree for this session.
/// The worktree is placed at `<repo-root>/.ommd-worktrees/<name>` on a new branch
/// named after `<name>`. On success the process cwd is switched into the worktree.
pub(crate) fn setup_worktree(requested: Option<String>) -> Result<std::path::PathBuf, String> {
    let out = repo_git::command(Path::new("."), &["rev-parse", "--show-toplevel"])
        .map_err(|e| e.to_string())?
        .output()
        .map_err(|e| format!("--worktree requires git, but failed to execute it: {}", e))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "--worktree requires a git repository (current directory is not inside one): {}",
            stderr.trim()
        ));
    }
    let repo_root = std::path::PathBuf::from(String::from_utf8_lossy(&out.stdout).trim().to_string());

    // 記錄進入 worktree 前的原始目錄，供 worktree 狀態持久化使用。
    let original_dir = std::env::current_dir()
        .map_err(|e| format!("failed to get current directory: {}", e))?;

    let name = match requested {
        Some(n) => {
            validate_worktree_name(&n)?;
            n
        }
        None => format!("ommd-{}", &Uuid::new_v4().simple().to_string()[..8]),
    };

    // 建立前確認解析符號連結後的位置（REQ-189 FR-189-16，D-228）；之後只用解析後的路徑。
    let wt_path =
        location::new_worktree(&repo_root, ".ommd-worktrees", &name).map_err(|e| e.to_string())?;
    // 擷取輸出：git 接觸不到終端機，就不會啟動 pager（D-114）。
    let added = repo_git::command(&repo_root, &["worktree", "add", "-b", &name])
        .map_err(|e| format!("--worktree: {e}"))?
        .arg(&wt_path)
        .output()
        .map_err(|e| format!("failed to execute 'git worktree add': {}", e))?;
    if !added.status.success() {
        return Err(format!(
            "'git worktree add' failed for '{}' (branch '{}' or path may already exist): {}",
            wt_path.display(),
            name,
            String::from_utf8_lossy(&added.stderr).trim()
        ));
    }
    std::env::set_current_dir(&wt_path)
        .map_err(|e| format!("failed to enter worktree {}: {}", wt_path.display(), e))?;
    if let Ok(dir) = std::env::current_dir() { oh_my_moda_agent::cwd_observer::entered(&dir); } // D-187
    oh_my_moda_config::trust::rebind(); // 同一個 repo，沿用啟動時的信任判定（D-114）
    oh_my_moda_config::path_rules::set_session_root();
    // 此時還沒有會話；`attach_history` 綁定會話時才寫入狀態檔（REQ-189 FR-189-17）。
    if let Some(warning) = state::enter(&wt_path, &original_dir, state::Entry::Created) {
        eprintln!("Warning: {warning}");
    }
    eprintln!("Created worktree '{}' at {}", name, wt_path.display());
    Ok(wt_path)
}

/// Resolve the MCP allow-list for this invocation.
///
/// An unreadable or invalid --mcp-config is fatal (exit 1): silently ignoring
/// the file would be worse than failing fast. In strict mode with no
/// --mcp-config, an empty allow-list is returned (no MCP servers may load).
/// D-052: outside strict mode, servers from the local／project／user scopes are
/// merged in (`commands::mcp::session_load`); --mcp-config entries win on name clashes.
/// D-080: the returned refusals map records configured-but-refused servers and
/// why (`denied`/`disabled`/`unapproved`), so `check_server` can tell them apart
/// from truly unconfigured servers.
/// D-179: a broken settings file may hide deny rules, so the list is then empty
/// and no `.mcp.json` approval is asked or recorded.
pub(crate) fn resolve_mcp_config(args: &Args) -> (McpConfig, McpRefusals) {
    // REQ-115：deniedMcpServers 隱藏的 server 不進入工具允許清單（形狀錯誤為致命錯誤）。
    let denied = match oh_my_moda_config::denied_mcp::DeniedMcpServers::load() {
        Ok(denied) => denied,
        Err(e) => {
            eprintln!("Error: {:#}", e);
            std::process::exit(1);
        }
    };
    let blocked = crate::commands::mcp::broken_settings::blocks_session(args, &denied);
    let mut refusals = McpRefusals::new();
    let flag = match args.mcp_config.as_deref() {
        Some(path) => match McpConfig::from_file(path) {
            Ok(_) if blocked => McpConfig::empty(),
            Ok(cfg) => {
                let mut kept = BTreeMap::new();
                for (name, server) in cfg.servers {
                    if denied.hide_and_log(&name, server.expanded()) {
                        refusals.insert(name, RefusalReason::Denied);
                    } else {
                        kept.insert(name, server);
                    }
                }
                let cfg = McpConfig { servers: kept };
                let names = cfg.server_names().join(", ");
                if args.strict_mcp_config {
                    eprintln!(
                        "[strict-mcp-config] loaded {} MCP server(s) from --mcp-config [{}]; only these are allowed",
                        cfg.len(),
                        names
                    );
                } else {
                    eprintln!("[mcp] loaded {} MCP server(s) from --mcp-config: {}", cfg.len(), names);
                }
                cfg
            }
            Err(e) => {
                eprintln!("Error: --mcp-config: {:#}", e);
                std::process::exit(1);
            }
        },
        None => {
            if args.strict_mcp_config {
                eprintln!("[strict-mcp-config] no --mcp-config provided; no MCP servers will be loaded");
            }
            McpConfig::empty()
        }
    };
    if blocked || args.strict_mcp_config {
        return (flag, refusals);
    }
    let (scoped, scoped_refusals) =
        crate::commands::mcp::session_load::load_for_session(mcp_pending_policy(args), &denied);
    refusals.extend(scoped_refusals);
    let merged = crate::commands::mcp::session_load::merge_flag(scoped, flag);
    // Fix 4：只保留確實沒進入允許清單的伺服器於 refusals（避免同名 --mcp-config 條目載入後仍記為拒絕）。
    refusals.retain(|name, _| merged.get(name).is_none());
    (merged, refusals)
}

/// D-052: interactive sessions ask about unapproved `.mcp.json` servers; `-p` skips
/// them with a one-line notice; subcommands (`ommd mcp list`…) skip them silently.
fn mcp_pending_policy(args: &Args) -> crate::commands::mcp::session_load::PendingPolicy {
    use crate::commands::mcp::session_load::PendingPolicy;
    use std::io::IsTerminal;
    if args.command.is_some() {
        PendingPolicy::Skip { notice: false }
    } else if !args.print && std::io::stdin().is_terminal() {
        PendingPolicy::Ask
    } else {
        PendingPolicy::Skip { notice: true }
    }
}

/// D-011: --permission-prompts auto 的單次啟動警告文字（來自 CLI 旗標或
/// `permissions.prompts = "auto"`；兩者皆視為 auto）。不直接輸出，由呼叫者
/// 決定印出時機（FR-249-01：需將警告壓在「Type /help」之前的單行）。
/// Printed to stderr only; stdout stays machine-readable.
pub(crate) fn auto_permission_prompts_warning() -> Option<String> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WARNED: AtomicBool = AtomicBool::new(false);
    if WARNED.swap(true, Ordering::Relaxed) {
        return None;
    }
    Some(
        "ommd: warning: auto permission prompts are in effect (--permission-prompts auto): \
         all tool calls are auto-approved; Bash has NO sandbox unless sandbox.enabled is true. Path isolation only blocks writes \
         into other linked worktrees of the same repository, and only when the cwd is a linked git \
         worktree or an EnterWorktree session is active; after entering a worktree (--worktree or EnterWorktree), \
         Write and Edit also cannot write into the main working tree, but Bash can; reads are never isolated — readable paths outside the cwd \
         (including ~/.config/ credential paths) are NOT protected."
            .to_string(),
    )
}

/// 收集本次啟動的所有純文字警告（settings 區段、`--permission-prompts auto`、沙箱不可用），
/// 不直接輸出，由呼叫者統一決定輸出順序與行數（FR-249-01 / AC-249-01：啟動前三行需
/// 含單行警告，第四行才是「Type /help for available commands.」，多條警告不得洗版）。
/// 同一行程內相同警告至多回傳一次（warning_lines_once / 自動提示旗標皆為 once）。
pub(crate) fn collect_startup_warnings(
    permission_prompts: Option<PermissionPrompts>,
    safe_mode: bool,
    fallback_model: Option<&str>,
    autocompact: Option<&str>,
    bare: bool,
) -> (Settings, Vec<String>) {
    // --bare 或環境變數 OMMD_SIMPLE=1 / CLAUDE_CODE_SIMPLE=1 啟用裸模式（FR-021-01）。
    // settings 的 `env` 區段由 launch_var 讀取的值即為啟動環境（非設定檔寫入），可啟用 bare。
    let bare = bare
        || oh_my_moda_config::settings_env::launch_var("OMMD_SIMPLE").as_deref() == Some("1")
        || oh_my_moda_config::settings_env::launch_var("CLAUDE_CODE_SIMPLE").as_deref() == Some("1");
    let report = oh_my_moda_config::settings::Settings::load_with_report_bare(safe_mode, bare);
    let mut warnings: Vec<String> = report.warning_lines_once();
    warnings.extend(project_allow::ignored_lines_once()); // D-114
    warnings.extend(oh_my_moda_config::path_rules::advice::startup_warnings()); // D-148；safe mode 也套用權限規則（D-174）
    let mut settings = report.settings;
    // REQ-323 FR-323-40：每個供應商的額外標頭在啟動時就以 ExtraHeaders 驗證，
    // 無效的標頭會讓該供應商停用（於 stderr 警告，不含標頭值）。
    warnings.extend(oh_my_moda_agent::model_access::header_validation_warnings(&settings));
    // REQ-176：cleanupPeriodDays 驗證（fail-closed）＋背景保留期 sweep（啟動不等待）。
    if let Err(msg) = oh_my_moda_cli::session::retention::startup(
        &report.sources,
        settings.permissions_fail_closed,
        &settings.permissions.plans_directory,
        safe_mode,
    ) {
        eprintln!("ommd: {msg}");
        std::process::exit(1);
    }
    endpoint_trust::exit_if_hook_policy_invalid(&settings); // D-177
    // REQ-175 FR-175-05(d)／FR-175-07／FR-175-08(a)：啟動守門（fail-closed）。
    if let Some(msg) = settings.startup_model_error() {
        eprintln!("ommd: {msg}");
        std::process::exit(1);
    }
    if let Some(prompts) = permission_prompts {
        settings.permissions.prompts = prompts;
    }
    // FR-173-09：須在下方閘門改寫 mode／prompts 之前，以要求值產生警告。
    gate_notice::warn_overridden(&settings, settings.permissions.mode, &mut warnings);
    // REQ-173：--permission-prompts auto 在 apply_gates_to_settings 之後才被套用，
    // 須重新套用閘門，否則 CLI 旗標可繞過 disableBypassPermissionsMode／disableAutoMode 閘門。
    let (gate_mode, gate_prompts) = oh_my_moda_config::permission_gate::apply_gate(
        settings.permissions.mode,
        settings.permissions.prompts,
        &settings.disable_bypass_gate,
        &settings.disable_auto_gate,
    );
    settings.permissions.mode = gate_mode;
    settings.permissions.prompts = gate_prompts;
    if let Some(raw) = fallback_model {
        // CLI override (FR-174-05)：parse-stage 純解析；空值／全無效視為未指定，保留
        // merge_and_validate 解析出的 settings 鏈。模型政策過濾屬 filter-stage（FR-174-13／
        // FR-175-10），僅於此處執行一次；旗標存在但全部被剔除時鏈視同未設並發單一警告。
        let primary = settings.model_name();
        let (chain, fwarnings) =
            oh_my_moda_config::settings::parse_fallback_model_flag(raw, &primary);
        for w in fwarnings {
            warnings.push(format!("warning: {w}"));
        }
        if let Some(chain) = chain {
            let (kept, removed) = settings.filter_fallbacks(&chain);
            if removed > 0 {
                warnings.push(format!(
                    "warning: fallbackModel：{removed} 個條目被模型政策移除"
                ));
            }
            settings.override_fallback((!kept.is_empty()).then_some(kept));
        }
        // chain is None：parse-stage 空值，視同未指定，settings 鏈保留（FR-174-05）。
    }
    if settings.permissions.prompts == PermissionPrompts::Auto {
        if let Some(w) = auto_permission_prompts_warning() {
            warnings.push(w);
        }
    }
    // REQ-094 FR-094-02：auto-compact 視窗優先序 --autocompact ＞ CLAUDE_CODE_AUTOCOMPACT_WINDOW
    // ＞ settings autoCompactWindow ＞ 舊鍵 context.autocompact ＞ 預設 auto（整個窗口，REQ-310）；非法值警告並略過。
    let (window, window_warnings) = oh_my_moda_config::autocompact_window::resolve_startup(
        autocompact, &settings.context.autocompact,
    );
    settings.context.autocompact = window;
    warnings.extend(window_warnings);
    warnings.extend(sandbox_notice::once(settings.sandbox.enabled)); // REQ-073
    oh_my_moda_agent::tool::sandbox::fix_paths(&settings.sandbox);
    (settings, warnings)
}

/// Load settings and apply CLI overrides (e.g. --permission-prompts).
/// Safe mode drops customizations only; policy, permissions and general settings still apply.
/// Invalid permission rules are skipped and reported on stderr (SA-125 / REQ-116).
pub(crate) fn load_settings(
    permission_prompts: Option<PermissionPrompts>,
    safe_mode: bool,
    fallback_model: Option<&str>,
    autocompact: Option<&str>,
    bare: bool,
) -> Settings {
    let (settings, mut warnings) =
        collect_startup_warnings(permission_prompts, safe_mode, fallback_model, autocompact, bare);
    for line in &warnings {
        eprintln!("{line}");
    }
    settings
}

/// D-057：把 `--permission-mode` 套到已載入的 settings（旗標優先於 settings 檔的
/// `permissions.mode`）。互動模式與 `--print` 共用；套用後重跑 REQ-173 閘門，
/// 旗標不得繞過 disableBypassPermissionsMode／disableAutoMode。
pub(crate) fn apply_permission_mode(settings: &mut Settings, mode: Option<PermissionMode>) {
    let Some(mode) = mode else { return };
    let (gate_mode, gate_prompts) = oh_my_moda_config::permission_gate::apply_gate(
        mode,
        settings.permissions.prompts,
        &settings.disable_bypass_gate,
        &settings.disable_auto_gate,
    );
    settings.permissions.mode = gate_mode;
    settings.permissions.prompts = gate_prompts;
}

/// D-397：背景工作階段（worker / attach / respawn）關聯的背景工作階段紀錄 id；
/// 非背景工作階段的行程回傳 None。
pub(crate) fn background_link_record_id() -> Option<String> {
    trust::linked_record_id().map(|id| id.to_string())
}

/// 將有效權限模式寫入背景工作階段紀錄（先讀再存，保留 pid/status 等其他欄位；
/// `store.save` 以暫存檔＋改名原子寫入，不會產生殘缺紀錄）（D-397）。
pub(crate) fn write_record_permission_mode(id: &str, mode: PermissionMode) -> Result<(), String> {
    let store = BackgroundSessionStore::with_default_dir();
    eprintln!("D397 DEBUG write_record_permission_mode: id = {id}, mode = {:?}, store dir = {:?}", mode, store.dir());
    let mut record = store.find_or_err(id)?;
    eprintln!("D397 DEBUG write_record_permission_mode: found record, old permission_mode = {:?}", record.permission_mode);
    record.permission_mode = Some(mode_to_string(mode));
    match store.save(&record) {
        Ok(()) => {
            eprintln!("D397 DEBUG write_record_permission_mode: save OK");
            Ok(())
        }
        Err(e) => {
            eprintln!("D397 DEBUG write_record_permission_mode: save ERR: {e}");
            Err(e)
        }
    }
}

/// 將 `PermissionMode` 序列化為設定檔／紀錄使用的字串（`manual`、`plan`、`bypassPermissions`…）。
/// `Manual` 對應 Claude Code 的 `default`，但紀錄與測試皆以 `manual` 為可讀寫值；
/// `from_str_value` 接受 `default` 與 `manual` 兩者，讀取不受影響。
fn mode_to_string(mode: PermissionMode) -> String {
    match mode {
        PermissionMode::Manual => "manual".to_string(),
        _ => serde_json::to_string(&mode)
            .ok()
            .map(|s| s.trim_matches('"').to_string())
            .unwrap_or_else(|| format!("{mode:?}")),
    }
}

/// D-397：若當前行程有關聯的背景工作階段紀錄，立即將 settings 中的
/// 有效權限模式寫回紀錄（供 attach/respawn 在 READO 前完成寫回，避免
/// pty 關閉前寫回尚未完成）。
pub(crate) fn record_current_permission_mode(settings: &Settings) -> Result<(), String> {
    let Some(record_id) = background_link_record_id() else {
        eprintln!("D397 DEBUG record_current_permission_mode: background_link_record_id() = None");
        return Ok(());
    };
    eprintln!("D397 DEBUG record_current_permission_mode: record_id = {record_id}, writing mode = {:?}", settings.permissions.mode);
    write_record_permission_mode(&record_id, settings.permissions.mode)
}

/// D-397：背景工作階段（worker / attach / respawn）在會話中切換時持續寫回
/// 權限模式；子代理（`PlanModeState` 被 clone，`on_change` 為 None）不寫紀錄。
/// 非背景工作階段的行程原樣回傳 `plan_mode`，不做任何事。
/// 初始寫回由 `record_current_permission_mode` 在 READO 前完成，此處只綁定 on_change。
pub(crate) fn attach_background_permission_mode_recorder(
    settings: &Settings,
    plan_mode: PlanModeState,
) -> PlanModeState {
    let Some(record_id) = background_link_record_id() else { return plan_mode };
    // Absent（無紀錄、無 CLI 旗標）時 apply_mode_with_notice 不寫回（effective = None），
    // 這裡在 READO 後補寫回 settings.permissions.mode（預設 manual）。
    if let Err(e) = write_record_permission_mode(&record_id, settings.permissions.mode) {
        eprintln!("Warning: could not record permission mode: {e}");
    }
    plan_mode.with_on_change(Arc::new({
        let record_id = record_id.clone();
        move |m| {
            if let Err(e) = write_record_permission_mode(&record_id, m) {
                eprintln!("Warning: could not record permission mode: {e}");
            }
        }
    }))
}

/// D-057：載入 settings ＋ `apply_permission_mode`（CLI 入口共用；`prompts` 由呼叫端給，
/// 讓 `--print` 傳入其 deny 預設）。
pub(crate) fn load_cli_settings(args: &Args, prompts: Option<PermissionPrompts>) -> Settings {
    let (mut settings, mut warnings) =
        collect_startup_warnings(prompts, args.safe_mode, args.fallback_model.as_deref(), args.autocompact.as_deref(), args.bare);
    // D-070：旗標套用後才決定 auto 模式說明（--permission-mode 可覆寫 settings defaultMode）。
    auto_mode_notice::apply_mode_with_notice(&mut settings, args.permission_mode, &mut warnings);
    for line in &warnings {
        eprintln!("{line}");
    }
    settings
}

/// Build the model used for `--print` and non-slash interactive input.
///
/// Uses the Anthropic Messages API (`POST {endpoint}/v1/messages`); endpoint,
/// credentials and model name come from the settings fallback chain (see
/// `Settings::model_access` / `model_name`), with an
/// explicit `--model` flag taking precedence over all of them.
pub(crate) fn build_model(settings: &Settings, model_override: Option<&str>) -> Arc<dyn Model> {
    let model = model_override
        .map(str::to_string)
        .unwrap_or_else(|| settings.model_name());
    // REQ-221 FR-221-08：每次請求重新解析（設定檔 > 憑證庫 > env），`auth login`／`/login`／
    // `/logout` 在同一 session 立即生效。FR-079-01／AC-079-03：都沒有時以已儲存的長效
    // setup-token 作為憑證（不以明文寫入日誌，NFR-079-04；網路交換僅 TLS，NFR-079-03）。
    model_access::model_for(settings, &model, |name| {
        Arc::new(
            model_access::anthropic_or_setup_token(settings, name)
                .with_default_thinking_budget(
                    oh_my_moda_config::always_thinking::enabled()
                        .then_some(oh_my_moda_model::thinking::DEFAULT_BUDGET_TOKENS),
                ),
        )
    })
}

/// 送給 moda 的模型名稱；`None` 表示由自訂供應商提供，不查 moda 的清單。
/// 供應商停用或名稱錯誤時印出原因，以結束碼 1 結束，不送請求。
pub(crate) fn moda_name_or_exit(settings: &Settings, requested: &str) -> Option<String> {
    let reason = match model_access::route(settings, requested) {
        Ok(model_access::Route::Moda(name)) => return Some(name),
        Ok(model_access::Route::Custom(_)) => return None,
        Ok(model_access::Route::Unavailable(model)) => model.to_string(),
        Err(e) => e,
    };
    eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&reason));
    std::process::exit(1)
}

/// 當模型不在 moda 清單且名稱含 `/`，列出已定義的自訂供應商（依 id 排序，不含 `moda`）。
/// 回傳 `None` 時不顯示此行。
pub(crate) fn defined_providers_line(settings: &Settings) -> Option<String> {
    let mut ids: Vec<String> = settings
        .custom_provider_ids()
        .into_iter()
        .filter(|id| settings.disabled_reason(id).is_none())
        .collect();
    if ids.is_empty() {
        return None;
    }
    Some(format!("Defined providers: {}", ids.join(", ")))
}

/// 模型不在端點清單時，說明 `modelOverrides` 把它換成哪個 ID；沒有對應時不印。
pub(crate) fn print_override_note(settings: &Settings, name: &str) {
    use oh_my_moda_agent::terminal_text::for_stderr;
    let wire = settings.wire_model(name);
    if wire != name {
        eprintln!("note: '{}' is overridden to '{}' by modelOverrides", for_stderr(name), for_stderr(wire));
    }
}

/// Fail-fast validation for an explicit `--model` flag: the requested model
/// must appear in the endpoint's `/v1/models` list. Exits with code 1 and a
/// stderr message (including the available list, or the fetch failure reason)
/// otherwise. Error messages carry the endpoint host only, never credentials.
pub(crate) async fn validate_model_override(settings: &Settings, requested: &str) {
    let Some(name) = moda_name_or_exit(settings, requested) else {
        // 自訂供應商：不查 moda 的 /models；檢查模型是否在供應商的 models 清單內，
        // 不在則查詢供應商，清單沒有或查詢失敗就以結束碼 1 結束。
        let target = match resolve_provider(settings, requested) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&e));
                std::process::exit(1);
            }
        };
        if let Err(reason) = oh_my_moda_agent::model_access::check(settings, &target).await {
            eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&reason));
            std::process::exit(1);
        }
        return;
    };
    endpoint_trust::exit_if_blocked(settings);
    let probe = model_access::anthropic_or_setup_token(settings, name.clone());
    let wire = settings.wire_model(&name);
    match probe.list_models().await {
        Ok(models) => {
            if !models.iter().any(|m| m == wire) {
                eprintln!(
                    "ommd: model '{}' is not available at this endpoint. Available models:",
                    oh_my_moda_agent::terminal_text::for_stderr(requested)
                );
                if models.is_empty() {
                    eprintln!("  (the endpoint returned an empty model list)");
                } else {
                    for m in &models {
                        eprintln!("  {}", oh_my_moda_agent::terminal_text::for_stderr(m));
                    }
                }
                if requested.contains('/') {
                    if let Some(line) = defined_providers_line(settings) {
                        eprintln!("{}", line);
                    }
                }
                print_override_note(settings, &name);
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&e.to_string()));
            std::process::exit(1);
        }
    }
}

/// REQ-022: 載入 `--config` 設定檔並套用覆寫；設定檔缺失、格式或值無效時
/// 印出原因並以非零退出碼結束。
pub(crate) fn apply_config(args: &mut Args) {
    oh_my_moda_config::rm_guard::clean_up(); // D-256
    // SA-017／REQ-050 FR-050-01：受限模式的環境變數在設定檔載入之前讀一次；設定檔的 env 不能啟用或關閉。
    args.restricted |= env_enables("OMMD_RESTRICTED") || env_enables("CLAUDE_CODE_RESTRICTED");
    if let Some(path) = args.config.as_deref() {
        match config_file::load(path) {
            Ok(overrides) => overrides.apply(args),
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
    }
    // SA-177：`opus` 等別名先展開，之後的政策、驗證與 modelOverrides 都用展開後的名稱。
    args.model = args.model.take().map(|name| oh_my_moda_config::model_policy::resolve_alias_str(&name));
    apply_debug(args);
    oh_my_moda_config::settings_env::log_applied();
    oh_my_moda_config::path_rules::set_session_root(); // D-148：相對規則的起點
    // SA-015：須在 --worktree 切換 cwd 之前註冊，相對路徑才以啟動目錄解析。
    for warning in oh_my_moda_config::add_dir::register(&args.add_dir) {
        eprintln!("{warning}");
    }
    register_protected_paths(args);
}

/// 行程環境變數是否為 `1`（只讀行程環境，不讀設定檔的 env 區塊）。
fn env_enables(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v == "1")
}

/// D-135：旗標指定的檔案與目錄也是受保護路徑；同樣須在切換 cwd 之前登記。
/// `--settings` 直接給 JSON 時，登記的是實際載入的檔案（`OMMD_SETTINGS_FILE`）。
fn register_protected_paths(args: &Args) {
    let settings = args.settings.as_ref().and_then(|_| std::env::var_os("OMMD_SETTINGS_FILE"));
    let paths = [
        args.plugin_dir.as_deref().map(Path::new),
        settings.as_deref().map(Path::new),
        args.mcp_config.as_deref().map(Path::new),
        args.agents.as_deref().map(Path::new),
    ];
    let paths: Vec<&Path> = paths.into_iter().flatten().collect();
    oh_my_moda_config::permission::protected::register_startup(&paths);
}

/// REQ-016：依 `--debug [filter]`／`--debug-file <path>` 啟用偵錯模式（在 `--config` 覆寫之後）。
/// `--debug-file` 無法開啟時印出錯誤並以 exit 1 結束；無效過濾器只警告（NFR-016-03）。
pub(crate) fn apply_debug(args: &Args) {
    use oh_my_moda_config::debug;
    match debug::init(args.debug.as_deref(), args.debug_file.as_deref()) {
        Ok(warnings) => warnings.iter().for_each(|w| eprintln!("{w}")),
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
    let Some(cfg) = debug::config() else { return };
    // 權限分類器既有的 debug 管道（REQ-180）與 --debug-file 寫同一檔。
    if let Some(f) = debug::file_handle() {
        use oh_my_moda_agent::classifier::{set_debug_sink, DebugSink};
        set_debug_sink(Some(std::sync::Arc::new(DebugSink::File(std::sync::Arc::new(std::sync::Mutex::new(f))))));
    }
    debug::log_with("startup", || {
        let cwd = std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default();
        let mode = if args.print { "print" } else if args.command.is_some() { "subcommand" } else { "interactive" };
        format!("ommd {} starting; mode={mode}; cwd={cwd}; debug filter: {}", crate::ommd_version(), cfg.filter.describe())
    });
}
