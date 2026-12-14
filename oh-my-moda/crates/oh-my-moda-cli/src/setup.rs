use crate::*;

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
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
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

    let name = match requested {
        Some(n) => {
            validate_worktree_name(&n)?;
            n
        }
        None => format!("ommd-{}", &Uuid::new_v4().simple().to_string()[..8]),
    };

    let wt_path = repo_root.join(".ommd-worktrees").join(&name);
    let status = std::process::Command::new("git")
        .arg("worktree")
        .arg("add")
        .arg("-b")
        .arg(&name)
        .arg(&wt_path)
        .current_dir(&repo_root)
        .status()
        .map_err(|e| format!("failed to execute 'git worktree add': {}", e))?;
    if !status.success() {
        return Err(format!(
            "'git worktree add' failed for '{}' (branch '{}' or path may already exist)",
            wt_path.display(),
            name
        ));
    }
    std::env::set_current_dir(&wt_path)
        .map_err(|e| format!("failed to enter worktree {}: {}", wt_path.display(), e))?;
    eprintln!("Created worktree '{}' at {}", name, wt_path.display());
    Ok(wt_path)
}

/// Check for --restricted and --dry-run mutual exclusion.
pub(crate) fn check_restricted_dry_run(args: &Args) {
    if args.restricted && args.dry_run {
        eprintln!("Error: Cannot use --restricted with --dry-run");
        std::process::exit(1);
    }
}

/// Resolve the MCP allow-list for this invocation.
///
/// An unreadable or invalid --mcp-config is fatal (exit 1): silently ignoring
/// the file would be worse than failing fast. In strict mode with no
/// --mcp-config, an empty allow-list is returned (no MCP servers may load).
pub(crate) fn resolve_mcp_config(args: &Args) -> McpConfig {
    check_restricted_dry_run(args);
    match args.mcp_config.as_deref() {
        Some(path) => match McpConfig::from_file(path) {
            Ok(cfg) => {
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
    }
}

/// D-011: warn once per process when auto permission prompts are in effect.
/// Effective auto can come from `--permission-prompts auto` or
/// `permissions.prompts = "auto"` in settings; warn either way.
/// Printed to stderr only; stdout stays machine-readable.
pub(crate) fn warn_auto_permission_prompts_once() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WARNED: AtomicBool = AtomicBool::new(false);
    if WARNED.swap(true, Ordering::Relaxed) {
        return;
    }
    eprintln!(
        "ommd: warning: auto permission prompts are in effect (--permission-prompts auto): \
         all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — \
         readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected."
    );
}

/// Load settings and apply CLI overrides (e.g. --permission-prompts).
/// In safe mode, no custom configuration is read; factory defaults are used.
/// Invalid permission rules are skipped and reported on stderr (SA-125 / REQ-116).
pub(crate) fn load_settings(
    permission_prompts: Option<PermissionPrompts>,
    safe_mode: bool,
    fallback_model: Option<&str>,
    allowed_tools: Option<Vec<String>>,
    disallowed_tools: Option<Vec<String>>,
) -> Settings {
    let report = oh_my_moda_config::settings::Settings::load_with_report(safe_mode);
    for line in report.warning_lines_once() {
        eprintln!("{line}");
    }
    let mut settings = report.settings;
    // CLI --allowed-tools / --disallowed-tools 優先於設定檔（CLI > 設定檔 > 預設）。
    if let Some(tools) = allowed_tools {
        settings.allowed_tools = Some(tools);
    }
    if let Some(tools) = disallowed_tools {
        settings.disallowed_tools = Some(tools);
    }
    // REQ-175 FR-175-05(d)／FR-175-07／FR-175-08(a)：啟動守門（fail-closed）。
    // Default 被 deny、或 enforce 下無可用條目、或 model.name 指定之模型不合規 → 拒絕啟動。
    if let Some(msg) = settings.startup_model_error() {
        eprintln!("ommd: {msg}");
        std::process::exit(1);
    }
    if let Some(prompts) = permission_prompts {
        settings.permissions.prompts = prompts;
    }
    // REQ-173：--permission-prompts auto 在 apply_gates_to_settings（load_with_report 內）之後才被套用，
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
        // CLI override (FR-174-05): same parse rules as settings; an all-invalid
        // value is treated as unspecified and the settings chain (if any) remains.
        // FR-174-13／FR-175-10：依模型政策過濾（全部移除 → 視同未指定）。
        let primary = settings.model_name();
        let (chain, warnings) = oh_my_moda_config::settings::parse_fallback_model_flag(
            raw,
            &primary,
            &settings.model_policy,
        );
        for w in warnings {
            eprintln!("warning: {w}");
        }
        if let Some(chain) = chain {
            settings.fallback_model = Some(chain);
        }
    }
    if settings.permissions.prompts == PermissionPrompts::Auto {
        warn_auto_permission_prompts_once();
    }
    settings
}

/// Build the model used for `--print` and non-slash interactive input.
///
/// Uses the Anthropic Messages API (`POST {endpoint}/v1/messages`); endpoint,
/// credentials and model name come from the settings fallback chain (see
/// `Settings::model_endpoint` / `model_api_key` / `model_name`), with an
/// explicit `--model` flag taking precedence over all of them.
pub(crate) fn build_model(settings: &Settings, model_override: Option<&str>) -> AnthropicModel {
    let model = model_override
        .map(str::to_string)
        .unwrap_or_else(|| settings.model_name());
    AnthropicModel::new(
        settings.model_endpoint_or_default(),
        settings.model_api_key(),
        model,
    )
}

/// Fail-fast validation for an explicit `--model` flag: the requested model
/// must appear in the endpoint's `/v1/models` list. Exits with code 1 and a
/// stderr message (including the available list, or the fetch failure reason)
/// otherwise. Error messages carry the endpoint host only, never credentials.
pub(crate) async fn validate_model_override(settings: &Settings, requested: &str) {
    let probe = build_model(settings, Some(requested));
    match probe.list_models().await {
        Ok(models) => {
            if !models.iter().any(|m| m == requested) {
                eprintln!(
                    "ommd: model '{}' is not available at this endpoint. Available models:",
                    requested
                );
                if models.is_empty() {
                    eprintln!("  (the endpoint returned an empty model list)");
                } else {
                    for m in &models {
                        eprintln!("  {}", m);
                    }
                }
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("ommd: {}", e);
            std::process::exit(1);
        }
    }
}
