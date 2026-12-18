use crate::*;
use crate::commands::args::agent_prompt::AgentPromptArgs;
use crate::commands::args::forward_subagent::ForwardSubagentArgs;
use crate::commands::auth::AuthCommands;
use crate::commands::background::BackgroundCommands;
use crate::commands::checkpoint::CheckpointArgs;
use crate::commands::insights::InsightsArgs;
use crate::commands::install::InstallArgs;
use crate::commands::mcp::McpCommands;
use crate::commands::purge::PurgeArgs;
use crate::commands::sandbox::SandboxArgs;
use crate::commands::statusline::StatusLineArgs;
use crate::commands::usage::UsageArgs;
use crate::commands::vim::VimArgs;
use serde_json;
use std::path::{Path, PathBuf};
#[derive(Debug, clap::Subcommand)]
pub(crate) enum SubagentCommands {
    /// Create a new subagent
    Create {
        /// Agent type to create
        #[clap(long)]
        agent: String,
        /// Isolation mode (none, worktree, remote)
        #[clap(long, default_value = "none")]
        isolation: String,
        /// JSON string or file path containing custom agent types
        #[clap(long)]
        agents: Option<String>,
        /// Treat --agents as a file path
        #[clap(long, action = clap::ArgAction::SetTrue)]
        agents_file: bool,
    },
    /// List all active subagents
    List,
    /// Get status of a subagent
    Status {
        /// UUID of the subagent
        uuid: String,
    },
    /// Terminate a subagent
    Terminate {
        /// UUID of the subagent
        uuid: String,
    },
    /// Send a message to a subagent
    Send {
        /// UUID of the subagent
        uuid: String,
        /// Message to send
        message: String,
    },
}
/// 長版說明：權限模型（SA-153 / REQ-153）。
/// 內容與 README「Permissions」一節及 docs/sandbox-settings-draft.md 保持一致。
pub(crate) const AFTER_LONG_HELP: &str = r#"PERMISSIONS (SA-153 / REQ-153)

  --permission-prompts and permissions.mode are two ORTHOGONAL axes:
    - permissions.mode (settings) selects the approval policy matrix
      (manual / acceptEdits / plan / auto / dontAsk / bypassPermissions).
    - --permission-prompts selects WHO answers a prompt the matrix raised:
      user (interactive, default) | auto (auto-approve) | deny (auto-deny).
      `--print` (non-interactive) implies `deny` unless overridden:
      unmatched tool calls are rejected without prompting.
      `--permission-prompts auto` remains available as an explicit opt-in.
    Neither axis implies the other; e.g. auto prompts + manual mode still
    consults the manual matrix, and deny prompts + bypassPermissions still
    enforces settings deny rules (deny > ask > allow).

  Mapping to Claude Code permission modes (approximate):
    ommd --permission-prompts user   ~ CC default / interactive prompting
    ommd --permission-prompts auto   ~ CC bypassPermissions (NOT "auto"):
                                       everything allowed except deny rules.
                                       WARNING: auto auto-approves ALL tool calls;
                                       ommd has NO sandbox and NO path isolation —
                                       readable paths outside the cwd (including
                                       ~/.config/ credential paths) are NOT protected.
                                       NOTE: ommd auto != CC auto — ommd has
                                       NO classifier safety net; it approves
                                       unconditionally (modulo deny rules).
    ommd --permission-prompts deny   ~ CC dontAsk: never prompt; unmatched
                                       calls are denied.

  Permission decision order: deny rules > ask rules > allow rules > mode default.
  - deny rules always win, including under bypassPermissions.
  - ask rules: interactive -> prompt; non-interactive -> deny.
  - Settings parse failure is fail-closed: permissions-related calls are
    denied (interactive sessions fall back to per-call prompts).

  KNOWN LIMITATION (FR-153-06, deferred to M3): composite commands are NOT
  split. A rule like `Bash(git stash)` can be bypassed with `cd x && git stash`.
  Do NOT treat ommd deny rules as a hard boundary for composite commands.

  Bash has NO OS-level sandbox: a permitted Bash call runs with your full
  user privileges. See docs/sandbox-settings-draft.md for the (draft only,
  not enforced) `sandbox.filesystem.denyRead` soft check and its limits.

SESSION SCRATCHPAD (REQ-197)

  ommd provides each session a dedicated scratchpad directory for intermediate
  products (drafts, scratch scripts, temporary output), so the model does not
  need to write into the project worktree or /tmp.

  - Path: <root>/ommd-<uid>/<slug>/<session-id>/scratchpad/
      <root> = OMMD_TMPDIR (if set and non-empty), else ${TMPDIR:-/tmp} (Unix)
             / %TEMP% (Windows).
      <slug> = cwd with every non-[A-Za-z0-9] char replaced by `-`.
      <session-id> = the session UUID (~/.moda/sessions/<id>.messages.jsonl).
  - ommd-<uid> is created with mode 0700 owned by the current user.
  - Reads/writes inside the scratchpad do not trigger permission prompts
    (user deny rules still take precedence; plan mode allows scratchpad writes).
  - Lifecycle: scratchpad lives for the session; it is cleared together with
    session data by purge/retention sweep (REQ-069/REQ-176), not by this REQ.
    OS /tmp cleanup may remove it earlier (documented limitation, not a defect).
  - OMMD_TMPDIR overrides the root; an unwritable root degrades gracefully
    (one stderr warning, no panic, session continues).
  - Hooks: PreToolUse/Stop stdin JSON includes "scratchpad_dir"; Bash tool
    subprocesses get OMMD_SCRATCHPAD_DIR=<path>.
  - `--bare`: omits the scratchpad notice from the system prompt only; the
    mechanism (directory, env, hook field, permission exemption) still runs.
NON-INTERACTIVE (-p / --print, REQ-012)

  ommd -p "your question" runs non-interactively: the prompt is assembled from
  positional arguments (or stdin when no positional prompt is given and stdin
  is not a terminal) and the response is printed to stdout.

  -p / --print is a boolean flag. The legacy form `--print <value>` still
  works but is DEPRECATED: it prints a warning on stderr and will be removed
  in 0.3.0. Use `ommd -p "<prompt>"` instead.

  --output-format <text|json|stream-json>   (default: text)
      text        plain answer text (default)
      json        a single JSON object on stdout: result, session_id,
                  is_error, subtype, num_turns, duration_ms, usage, ...
      stream-json newline-delimited JSON events: system (init) ->
                  assistant/user/stream_event* -> result (final).

  --include-partial-messages
      Also emit raw SSE stream_event events. Only valid with
      --output-format stream-json; otherwise exits with code 2.

  NOTE (--print deny default & answer trustworthiness):
  With the default `--print` deny mode, tool calls are rejected without
  prompting; the model may still emit an answer, but it may be UNVERIFIED
  by any tool. ommd currently reports denials only as human-readable text
  on stderr; consumers can only string-match. Neither --output-format json
  (result envelope: type/subtype/is_error/result/session_id/usage/...) nor
  stream-json carries structured denial information — a denied tool call
  appears only as a tool_result with is_error: true and human-readable
  text. Structured denial surfacing (e.g. Claude Code's permission_denials)
  is a new feature tracked as a separate REQ and is NOT available today.

  Environment: OMMD_NONINTERACTIVE=1 is set in the environment of the
  non-interactive run (visible to tool subprocesses).
  "#;
#[derive(Debug, clap::Parser)]
#[command(bin_name = "ommd", author, version = ommd_version(), about, long_about = None, disable_version_flag = true)]
#[command(after_long_help = AFTER_LONG_HELP)]
pub struct Args {
    /// Print version
    #[arg(short = 'v', short_alias = 'V', long = "version", action = clap::ArgAction::Version)]
    pub(crate) version: Option<bool>,
    /// Verbose output
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) verbose: bool,
    /// Enable device code flow authentication mode
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) device_code_flow: bool,
    #[command(subcommand)]
    pub(crate) command: Option<Commands>,
    /// Download startup files
    #[arg(long)]
    pub(crate) startup_download: bool,
    /// Load plugins from the specified directory or .zip file
    #[arg(long)]
    pub(crate) plugin_dir: Option<String>,
    /// Download a plugin .zip from the specified URL and load it for this session
    #[arg(long, value_name = "URL")]
    pub(crate) plugin_url: Option<String>,
    /// --tools flag：要開放的內建工具清單；`std::vec::Vec<String>`（clap derive 將 `Vec<T>` 視為多值，見 parse_tools，REL-v0.1.4）。
    #[arg(long, value_name = "TOOLS", value_parser = crate::tools::parse_tools)]
    pub(crate) tools: Option<std::vec::Vec<String>>,
    /// Disable all slash commands
    #[arg(long, default_value_t = false)]
    pub(crate) disable_slash_commands: bool,
/// Deprecated: interactive mode is now the default. Kept as an alias (Claude Code parity)
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) interactive: bool,
    /// Print the response to stdout and exit (non-interactive); prompt from PROMPT arguments or stdin when none given and stdin is not a terminal. `--print <value>` deprecated (warning); non-interactive implies `--permission-prompts deny`; paste collapsing disabled (REQ-201 OQ-4).
    #[arg(short = 'p', long, action = clap::ArgAction::SetTrue)]
    pub(crate) print: bool,
    /// JSON Schema file path used to validate CLI input/output (REQ-019).
    #[arg(long, value_name = "PATH")]
    pub(crate) json_schema: Option<std::path::PathBuf>,
    /// Paste cache directory for folded paste contents (default: ~/.moda/paste-cache).
    /// File 0600 / directory 0700 (REQ-201 FR-201-05, OQ-2).
    #[arg(long)]
    pub(crate) paste_cache_dir: Option<std::path::PathBuf>,
    /// Maximum number of agentic loop turns before the loop stops.
    /// Applies to `--print` mode only; interactive rejects with exit code 2, use `-p`
    /// or `OMMD_MAX_ITERATIONS`.
    #[arg(long, value_name = "N")]
    pub(crate) max_turns: Option<u32>,
    /// Maximum tokens the model may generate (REQ-015).
    #[arg(long, value_name = "N")]
    pub(crate) max_tokens: Option<String>,
    /// Output format for --print mode: text (default), json, or stream-json (JSONL events)
    #[arg(long, value_name = "FORMAT", default_value = "text", value_parser = ["text", "json", "stream-json"])]
    pub(crate) output_format: String,
    /// Include raw SSE stream_event events in stream-json output (requires --output-format stream-json)
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) include_partial_messages: bool,
    /// Model to use for this invocation (overrides settings model.name / OMMD_MODEL)
    #[arg(long, value_name = "NAME")]
    pub(crate) model: Option<String>,
    /// Path to a custom settings file
    #[arg(long)]
    pub(crate) settings: Option<std::path::PathBuf>,
    /// Comma-separated list of setting sources to load (user,project,local)
    #[arg(long)]
    pub(crate) setting_sources: Option<String>,
    /// Fallback model chain, comma-separated (`--fallback-model b,c`); overrides
    /// settings `fallbackModel` for this session (invalid entries dropped).
    #[arg(long = "fallback-model", value_name = "MODELS")]
    pub(crate) fallback_model: Option<String>,
    /// List model ids offered by the configured endpoint, one per line, then exit
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) list_models: bool,
    /// Initial prompt for interactive mode: sent as the first message (e.g. ommd "your question")
    #[arg(value_name = "PROMPT", num_args = 0..)]
    pub(crate) prompt: Vec<String>,
    /// Append custom text to the system prompt
    #[arg(long)]
    pub(crate) append_system_prompt: Option<String>,

    /// REQ-197-03: bare mode—minimal system prompt with zero extra injection.
    /// The scratchpad mechanism (directory creation, permission exemption,
    /// `OMMD_SCRATCHPAD_DIR` env, hook `scratchpad_dir` field) still operates;
    /// only the system prompt notice is omitted.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) bare: bool,

    /// Download a file from the model endpoint and save to a relative path (format: file_id:relative_path)
    #[arg(long, value_name = "spec", action = clap::ArgAction::Append)]
    pub(crate) file: Vec<String>,

    /// Enable IDE integration mode
    #[arg(long)]
    pub(crate) ide: bool,

    /// Restore the session previously tagged with a PR number or URL (via --pr). Exits 1 if none is tagged.
    #[arg(long)]
    pub(crate) from_pr: Option<String>,

    /// Tag the session loaded/created via --session-id with a PR identifier (number or URL)
    #[arg(long, value_name = "PR")]
    pub(crate) pr: Option<String>,

    /// Use a specific session ID (UUID). If it does not exist, a new session is created with that ID.
    #[arg(long, value_name = "UUID")]
    pub(crate) session_id: Option<String>,

    /// Continue the most recent session in the current directory (REQ-010 / FR-010-10)
    #[arg(short = 'c', long = "continue", action = clap::ArgAction::SetTrue)]
    pub(crate) continue_session: bool,

    /// Resume a session by ID or name. Bare --resume opens an interactive picker (interactive sessions only)
    #[arg(short = 'r', long = "resume", num_args = 0..=1, value_name = "SESSION")]
    pub(crate) resume: Option<Option<String>>,

    /// Run the agentic loop: enter continuous interactive mode and keep accepting
    /// commands/tasks until `exit` or EOF (REQ-016 / FR-016-01). `--run` takes
    /// priority over `--print`; `-r` is already taken by `--resume`, so `--run`
    /// is long-only.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) run: bool,

    /// When resuming, create a new session ID instead of reusing the original (use with --resume or --continue)
    #[arg(long)]
    pub(crate) fork_session: bool,

    /// Set the session display name
    #[arg(long)]
    pub(crate) name: Option<String>,

    /// Enable Chrome browser UI (on by default when Chrome integration is available).
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) chrome: bool,

    /// Do not launch or connect to the Chrome browser UI; keep the session in
    /// terminal mode. Takes precedence over `--chrome` when both are given
    /// (REQ-058 / AC-058-02).
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) no_chrome: bool,

    /// Do not persist session state to disk; the session is lost on exit and cannot be resumed
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) no_session_persistence: bool,

    /// Run in background mode (daemon)
    #[arg(short = 'b', long)]
    pub(crate) background: bool,

    /// Enable or disable prompt suggestions (default: true)
    #[arg(long, value_name = "VALUE", default_value_t = true, action = clap::ArgAction::Set)]
    pub(crate) prompt_suggestions: bool,
    /// Replay user messages from stdin to stdout
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) replay_user_messages: bool,

    /// Default agent type to use (fallback to "default" if not found)
    #[clap(long)]
    pub(crate) agent: Option<String>,

    /// JSON string or file path containing custom agent types
    #[clap(long)]
    pub(crate) agents: Option<String>,

    /// Treat --agents as a file path
    #[clap(long, action = clap::ArgAction::SetTrue)]
    pub(crate) agents_file: bool,

    /// Who answers permission prompts: user (interactive, default), auto (auto-approve), deny (auto-deny).
    /// `auto` auto-approves ALL tool calls; ommd has NO sandbox and NO path isolation —
    /// readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
    /// Note: `--print` without this flag implies `deny` (Claude Code parity); `auto` is an explicit opt-in.
    /// See the PERMISSIONS section below (ommd --help) for the full semantics, the mapping to
    /// Claude Code permission modes, and current limitations.
    #[arg(long, value_name = "TARGET", value_parser = parse_permission_prompts)]
    pub(crate) permission_prompts: Option<PermissionPrompts>,

    /// Permission mode for the agent: manual (default), plan, accept, auto.
    /// See the PERMISSIONS section below (ommd --help) for the full semantics.
    #[arg(long, value_name = "MODE", value_parser = parse_permission_mode)]
    pub(crate) permission_mode: Option<PermissionMode>,

    /// Safe mode：停用所有自訂設定（settings、plugins、keybindings、hooks、skills）。
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) safe_mode: bool,

    /// Autocompact threshold (REQ-107 / REQ-009): `tokens:<N>`, number, `auto`, `disabled`.
    #[arg(long, value_name = "THRESHOLD")]
    pub(crate) autocompact: Option<String>,
    /// Path to MCP server config JSON file ({"mcpServers": {...}}).
    #[arg(long, value_name = "PATH")]
    pub(crate) mcp_config: Option<String>,

    /// Only allow MCP servers explicitly listed in --mcp-config; disallow all custom or dynamically loaded MCP servers
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) strict_mcp_config: bool,

    /// Restrict MCP server to only execute commands listed in allowed_commands
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) restricted: bool,

    /// Use tmux to manage the session
    #[arg(long)]
    pub(crate) tmux: bool,

    /// Dry-run mode: simulate MCP server execution without actually running commands.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) dry_run: bool,

    /// Create a git worktree for this session and run inside it (optional name).
    #[arg(short = 'w', long, value_name = "NAME", num_args = 0..=1)]
    pub(crate) worktree: Option<Option<String>>,

    /// Project name for memory operations (default: current directory, Claude Code encoded)
    #[arg(long, global = true)]
    pub(crate) project: Option<String>,

    /// Start a remote control server (optionally with a session name; default name: "default")
    #[arg(long, value_name = "NAME", num_args = 0..=1, default_missing_value = "default")]
    pub(crate) remote_control: Option<String>,

    /// Prefix for auto-generated remote control session names (e.g., "test-" → "test-<suffix>")
    #[arg(long, value_name = "PREFIX")]
    pub remote_control_session_name_prefix: Option<String>,

    /// Connect to a remote control server (host[:port], default port 15001). Authenticates with $OMMD_REMOTE_KEY
    #[arg(long, value_name = "ADDR")]
    pub(crate) remote_control_client: Option<String>,

    /// Cloud 功能 (--cloud) 允許使用者建立或附加至遠端雲端會話
    #[arg(long, value_name = "DESCRIPTION|SESSION_ID|URL")]
    pub(crate) cloud: Option<String>,

    /// REQ-022: 載入 JSON/YAML 設定檔路徑；設定檔中的選項覆寫預設參數。
    #[arg(long, value_name = "PATH")]
    pub(crate) config: Option<PathBuf>,
    /// Forward subagent text/thinking blocks as assistant/user messages with `parent_tool_use_id`.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) forward_subagent_text: bool,

    /// Restore a session and enable teleport mode. Optionally specify a session ID to teleport to.
    #[arg(long, value_name = "SESSION", num_args = 0..=1)]
    pub(crate) teleport: Option<Option<String>>,
    /// Enable VS Code Insiders built-in editor
    #[arg(long)]
    pub(crate) vscode_insiders: bool,
}

impl Args {
    /// `--no-chrome` wins over `--chrome` when both are present (REQ-058 / FR-058-02).
    #[allow(dead_code)]
    pub(crate) fn chrome_enabled(&self) -> bool {
        self.chrome && !self.no_chrome
    }
}

/// Parse the --permission-prompts value. Returns an error listing valid values on failure.
pub(crate) fn parse_permission_prompts(s: &str) -> Result<PermissionPrompts, String> {
    PermissionPrompts::from_str_value(s)
}

/// Parse the --permission-mode value. Returns an error listing valid values on failure.
pub(crate) fn parse_permission_mode(s: &str) -> Result<PermissionMode, String> {
    match s.to_lowercase().as_str() {
        "manual" => Ok(PermissionMode::Manual),
        "plan" => Ok(PermissionMode::Plan),
        "accept" => Ok(PermissionMode::Accept),
        "auto" => Ok(PermissionMode::Auto),
        _ => Err(format!(
            "invalid permission mode '{}': expected one of 'manual', 'plan', 'accept', 'auto'",
            s
        )),
    }
}
/// Validate a user-supplied worktree name: ASCII alphanumerics plus '-', '_' and '.',
/// no leading/trailing '.', no "..", no ".lock" suffix (invalid as a git ref component).
pub(crate) fn validate_worktree_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("worktree name must not be empty".to_string());
    }
    if name.len() > 64 {
        return Err(format!("worktree name '{}' is too long (max 64 chars)", name));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(format!(
            "invalid worktree name '{}': only ASCII letters, digits, '-', '_' and '.' are allowed",
            name
        ));
    }
    if name.starts_with('.') || name.ends_with('.') {
        return Err(format!("invalid worktree name '{}': must not start or end with '.'", name));
    }
    if name.contains("..") {
        return Err(format!("invalid worktree name '{}': must not contain '..'", name));
    }
    if name.ends_with(".lock") {
        return Err(format!("invalid worktree name '{}': must not end with '.lock'", name));
    }
    Ok(())
}
/// NFR-056-02: validate `--name` before any session-store access; rejects empty/whitespace-only names and names longer than 300 Unicode scalar values; never logs the name itself.
pub(crate) fn validate_session_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("--name must not be empty".to_string());
    }
    let len = name.chars().count();
    if len > 300 {
        return Err(format!("--name is too long ({} characters, max 300)", len));
    }
    Ok(())
}
/// REQ-196：`--max-turns` 僅 `--print` 模式可用；`print` 為 true 時把 `N` 寫入 `OMMD_MAX_ITERATIONS`；純互動模式下印出錯誤並 `exit 2`，指引使用者改用 `-p` 或 `OMMD_MAX_ITERATIONS`。
pub(crate) fn apply_max_turns(print: bool, max_turns: Option<u32>) {
    if print {
        if let Some(n) = max_turns {
            // SAFETY: 在 tokio 執行緒與任何子執行緒啟動前呼叫，環境變數不會被並行存取。
            unsafe {
                std::env::set_var("OMMD_MAX_ITERATIONS", n.to_string());
            }
        }
    } else if max_turns.is_some() {
        eprintln!("Error: --max-turns is only supported with --print (-p). Use 'ommd -p \"<prompt>\" --max-turns N' or set OMMD_MAX_ITERATIONS to override the iteration limit in interactive mode.");
        std::process::exit(2);
    }
}
/// `--settings` 的 file-or-json 解析（Claude Code parity：main.rs 僅保留分派）。
/// JSON 物件字串寫入臨時檔案，作為 custom（最高優先級）settings source 載入；
/// 否則原樣回傳為檔案路徑。在 tokio 執行緒啟動前由 main.rs 呼叫。
pub(crate) fn apply_settings_arg(settings: &Option<PathBuf>) {
    if let Some(value) = settings {
        let resolved = resolve_settings_file(value);
        // SAFETY: 同 apply_max_turns：tokio runtime 與任何子執行緒啟動前呼叫，
        // 環境變數不會被並行存取。
        unsafe {
            std::env::set_var("OMMD_SETTINGS_FILE", resolved.as_os_str());
        }
    }
}

/// 解析 `--settings` 值（Claude Code parity：file-or-json）。
/// 若值為 JSON 物件字串（以 `{` 開頭且可解析），寫入臨時檔案並回傳該路徑，
/// 使其作為 custom（最高優先級）settings source 載入；否則原樣回傳為檔案路徑。
fn resolve_settings_file(value: &Path) -> PathBuf {
    let trimmed = value.to_str().unwrap_or("").trim();
    if trimmed.starts_with('{') && serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
        let tmp_path = std::env::temp_dir().join("ommd-settings-override.json");
        if std::fs::write(&tmp_path, trimmed).is_ok() {
            return tmp_path;
        }
    }
    value.to_path_buf()
}

#[derive(Debug, clap::Subcommand)]
pub(crate) enum Commands {
    /// Forward a prompt to a subagent
    ForwardSubagent {
        #[arg(long)]
        subagent_type: String,
        #[arg(long)]
        prompt: String,
        #[arg(long)]
        task_id: Option<String>,
        #[arg(long)]
        metadata: Option<String>,
        /// 呼叫此子代理的 tool_use id；與 `--forward-subagent-text` 併用時標記為 `parent_tool_use_id`（未給則為 null）。
        #[arg(long)]
        parent_tool_use_id: Option<String>,
    },
    /// 受理程式執行（REQ-108）：`[path]` 將該程式加入允許清單；省略則列出最近變更的程式。
    AcceptProgram { #[arg(value_name = "PATH")] path: Option<PathBuf> },
    /// Prompt an agent by name or label
    AgentPrompt(AgentPromptArgs),
    /// 列出所有背景會話（REQ-104 FR-104-01；對標 `claude agents`）。
    Agents,
    /// 附加至指定的背景會話（REQ-104 FR-104-02；對標 `claude attach`）。
    Attach { id: String },
    #[command(subcommand)]
    AutoMode(crate::commands::auto_mode::AutoModeCommands),
    /// Manage subagents
    #[command(subcommand)]
    Subagent(SubagentCommands),
    /// Manage Herdr agent instances
    #[command(subcommand)]
    Instance(InstanceCommands),
    /// 停止指定的背景會話（REQ-104 FR-104-04；對標 `claude stop`）。
    Kill { id: String },
    /// 顯示指定背景會話的日誌輸出（REQ-104 FR-104-03；對標 `claude logs`）。
    Logs { id: String },
    /// Manage MCP servers
    #[command(subcommand)]
    Mcp(McpCommands),
    /// Manage background sessions
    #[command(subcommand)]
    Session(SessionCommands),
    /// Manage project memory files
    #[command(subcommand)]
    Memory(MemoryCommand),
    /// Manage plugins
    #[command(subcommand)]
    Plugin(PluginCommands),
    /// Manage authentication (login/logout/status) (REQ-221)
    #[command(subcommand)]
    Auth(AuthCommands),
    /// Set up a long-lived authentication token for CI/headless use (REQ-079).
    SetupToken,
    /// Manage background sessions (REQ-062)
    #[command(subcommand)]
    Background(BackgroundCommands),
    /// Checkpointing / rewind management (REQ-074 / FR-074-01～08).
    Checkpoint(CheckpointArgs),
    /// Visualize current context window usage as a colored grid (REQ-080).
    Context {
        /// Pass `all` to expand the per-item breakdown (default: compressed grid).
        #[arg(value_name = "MODE")]
        mode: String,
    },
    /// Diagnose installation health (REQ-065).
    Doctor,
    /// Purge local project data (REQ-069).
    Purge(PurgeArgs),
    /// 重新生成指定的背景會話；未指定 id 則重新生成最後一個會話（REQ-104 FR-104-06；對標 `claude respawn`）。
    Respawn { id: Option<String> },
    /// 移除指定的背景會話（REQ-104 FR-104-05；對標 `claude rm`）。
    Rm { id: String },
    /// 自我更新：查詢並安裝較新版本（REQ-072）。`upgrade` 為別名。
    #[command(alias = "upgrade")]
    Update,
    /// Import settings from other AI coding tools (REQ-068：codex/gemini/cursor）。
    Import {
        /// 來源代理（codex／gemini／cursor）；未提供時啟動互動式選擇。
        #[arg(value_name = "SOURCE")]
        source: Option<String>,
        /// 僅列出將匯入的項目與目標路徑，不寫入任何檔案。
        #[arg(long, action = clap::ArgAction::SetTrue)]
        dry_run: bool,
        /// 跳過互動確認；非互動模式下必須以 --yes=<digest> 提供 digest。
        #[arg(short = 'y', long, num_args = 0..=1, value_name = "DIGEST")]
        yes: Option<Option<String>>,
    },
    Insights(InsightsArgs),
    /// 安裝 Claude Code 原生建置（REQ-102）：`[target]` 為 stable、latest 或版本號。
    Install(InstallArgs),
    Keybindings,
    /// Sandbox (REQ-073): shell 命令 FS/網路隔離、憑證遮罩、excludedCommands、failIfUnavailable。
    Sandbox(SandboxArgs),
    /// 設定與查詢 statusLine（REQ-076 / FR-076-05）。
    StatusLine(StatusLineArgs),
    /// 停止指定的背景會話（REQ-104 FR-104-04；對標 `claude stop|kill`）。
    Stop { id: String },
    /// Vim 編輯模式狀態查詢與會話內切換（REQ-077）。
    Vim(VimArgs),
    /// Session 用量與預估花費（REQ-081）。`/cost` 與 `/stats` 為別名。
    #[command(alias = "cost", alias = "stats")]
    Usage(UsageArgs),
    /// 管理超額用量額度（REQ-081）。非互動模式下不發請求。
    UsageCredits,
}
#[derive(Debug, clap::Subcommand)]
pub(crate) enum PluginCommands {
    /// Install a plugin
    Install {
        /// Name or URL of the plugin to install
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Specific version to install
        #[arg(long)]
        version: Option<String>,
        /// Force reinstallation
        #[arg(long, action = clap::ArgAction::SetTrue)]
        force: bool,
    },
    /// List installed plugins
    List {
        /// Show detailed information
        #[arg(long, action = clap::ArgAction::SetTrue)]
        verbose: bool,
    },
    /// Enable a plugin
    Enable {
        /// Name of the plugin to enable
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Disable a plugin
    Disable {
        /// Name of the plugin to disable
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Uninstall a plugin (alias: remove)
    #[command(alias = "remove")]
    Uninstall {
        /// Name of the plugin to uninstall
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Remove all associated data
        #[arg(long, action = clap::ArgAction::SetTrue)]
        purge: bool,
    },
    /// Update a plugin to the latest version
    Update {
        /// Name of the plugin to update (if omitted, updates all plugins)
        #[arg(value_name = "PLUGIN")]
        plugin: Option<String>,
        /// Force update even if already up to date
        #[arg(long, action = clap::ArgAction::SetTrue)]
        force: bool,
    },
    /// Validate a plugin or marketplace manifest at <path>
    Validate {
        /// Path of the plugin directory or marketplace manifest to validate
        #[arg(value_name = "PATH")]
        path: String,
    },
    /// Show detailed information about a plugin
    Details {
        /// Name of the plugin to show details for
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
    /// Initialize a new plugin project
    Init {
        /// Name of the plugin
        #[arg(value_name = "NAME")]
        name: String,
        /// Directory to create the plugin in (defaults to ~/.claude/skills/)
        #[arg(long, value_name = "DIRECTORY")]
        directory: Option<String>,
        /// Description of the plugin
        #[arg(long)]
        description: Option<String>,
        /// Author of the plugin
        #[arg(long)]
        author: Option<String>,
    },
    /// Create a new plugin project (alias for init)
    New {
        /// Name of the plugin
        #[arg(value_name = "NAME")]
        name: String,
        /// Directory to create the plugin in (defaults to ~/.claude/skills/)
        #[arg(long, value_name = "DIRECTORY")]
        directory: Option<String>,
        /// Description of the plugin
        #[arg(long)]
        description: Option<String>,
        /// Author of the plugin
        #[arg(long)]
        author: Option<String>,
    },
    /// Run tests for a plugin
    Test {
        /// Name of the plugin to test
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Run tests in verbose mode
        #[arg(long, action = clap::ArgAction::SetTrue)]
        verbose: bool,
    },
    /// Evaluate a plugin's performance or functionality
    Eval {
        /// Name of the plugin to evaluate
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Target to evaluate against (e.g., a benchmark, a specific feature)
        #[arg(long)]
        target: Option<String>,
        /// Options for the evaluation
        #[arg(long)]
        options: Option<String>,
    },
    /// Manage plugin marketplace
    Marketplace {
        #[command(subcommand)]
        subcommand: MarketplaceSubcommands,
    },
    /// Remove unused plugins and associated data
    Prune {
        /// Skip confirmation prompt
        #[arg(long, action = clap::ArgAction::SetTrue)]
        yes: bool,
    },
    /// Restore a plugin from set-aside files
    RestoreSetAside {
        /// Name of the plugin to restore
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Options for restoration
        #[arg(long)]
        options: Option<String>,
    },
    /// Tag a plugin version
    Tag {
        /// Name of the plugin to tag
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Tag name to apply
        #[arg(long)]
        name: String,
        /// Options for tagging
        #[arg(long)]
        options: Option<String>,
    },
    /// Configure a plugin's settings
    Configure {
        /// Name of the plugin to configure
        #[arg(value_name = "PLUGIN")]
        plugin: String,
        /// Options for configuration
        #[arg(long)]
        options: Option<String>,
    },
}
#[derive(Debug, clap::Subcommand)]
pub(crate) enum MarketplaceSubcommands {
    /// Search for plugins in the marketplace
    Search {
        /// Search query
        #[arg(value_name = "QUERY")]
        query: String,
        /// Maximum number of results to return
        #[arg(long, default_value_t = 10)]
        limit: u32,
    },
    /// Show details about a marketplace plugin
    Info {
        /// Name or ID of the plugin to show info for
        #[arg(value_name = "PLUGIN")]
        plugin: String,
    },
}
#[derive(Debug, clap::Subcommand)]
pub(crate) enum InstanceCommands {
    /// List all Herdr instances
    List,
    /// Start an agent instance
    Start {
        /// Label of the instance (e.g., swe-3, lead, pm)
        label: String,
    },
    /// Stop an agent instance
    Stop {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
    /// Restart an agent instance
    Restart {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
    /// Get logs for an agent instance
    Logs {
        /// Pane ID of the instance (e.g., wD:pT)
        pane_id: String,
    },
}
