use crate::*;
use crate::commands::args::agent_prompt::AgentPromptArgs;
use crate::commands::auth::AuthCommands;
use crate::commands::background::BackgroundCommands;
use crate::commands::checkpoint::CheckpointArgs;
use crate::commands::insights::InsightsArgs;
use crate::commands::install::InstallArgs;
use crate::commands::mcp::McpCommands;
use crate::commands::purge::PurgeArgs;
use crate::commands::sandbox::SandboxArgs;
use crate::commands::statusline::StatusLineArgs;
use crate::commands::todo::TodoCommand;
use crate::commands::usage::UsageArgs;
use crate::commands::vim::VimArgs;
pub(crate) use self::apply::apply_max_turns;
pub(crate) use self::instance::InstanceCommands;
pub(crate) use self::marketplace::MarketplaceSubcommands;
pub(crate) use self::parse::{parse_permission_mode, parse_permission_prompt_tool, parse_permission_prompts};
pub(crate) use self::plugin::{InitArgs, PluginCommands};
pub(crate) use self::subagent::SubagentCommands;
pub(crate) use self::validate::{validate_session_name, validate_worktree_name};
use serde_json;
use std::path::{Path, PathBuf};

mod apply;
mod help;
pub(crate) mod input_format;
mod instance;
pub(crate) mod launch_paths;
mod marketplace;
pub(crate) mod max_budget;
pub(crate) mod output_format;
mod parse;
mod plugin;
mod subagent;
mod system_prompt_files;
mod validate;

pub(crate) use crate::args::help::AFTER_LONG_HELP;

#[derive(Debug, clap::Parser)]
#[command(bin_name = "ommd", author, version = ommd_version(), about = "oh my jet — an AI coding assistant", long_about = None, disable_version_flag = true)]
#[command(after_long_help = AFTER_LONG_HELP)]
pub struct Args {
    /// Print version
    #[arg(short = 'v', short_alias = 'V', long = "version", action = clap::ArgAction::SetTrue)]
    pub(crate) version: Option<bool>,
    /// Verbose output
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) verbose: bool,
    /// Enable debug mode with optional category filtering (e.g., "hooks,mcp" or "!hooks,!mcp")
    #[arg(short = 'd', long = "debug", value_name = "filter", num_args = 0..=1, default_missing_value = "")]
    pub(crate) debug: Option<String>,
    /// Write debug logs to a specific file path (implicitly enables debug mode)
    #[arg(long = "debug-file", value_name = "path")]
    pub(crate) debug_file: Option<PathBuf>,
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
    /// --tools flag：要開放的內建工具（原始引數；逗號與空白切分見 `tools::tool_tokens`）。
    /// 未指定時為空。`num_args = 1..` 讓 `--tools Bash Edit Read` 收集每一個引數（REQ-016 FR-016-01）。
    #[arg(long, value_name = "TOOLS", num_args = 1..)]
    pub(crate) tools: Vec<String>,
    /// Tools that run without prompting, e.g. "Bash(git *) Edit" (comma or space separated; REQ-013)
    #[arg(long = "allowed-tools", visible_alias = "allowedTools", value_name = "TOOLS")]
    pub(crate) allowed_tools: Vec<String>,
    /// Tools that are denied and removed from the model's tools, e.g. "Bash" (REQ-013)
    #[arg(long = "disallowed-tools", visible_alias = "disallowedTools", value_name = "TOOLS")]
    pub(crate) disallowed_tools: Vec<String>,
    /// Additional directories to allow tool access to (space separated or repeated; REQ-015).
    /// Relative paths resolve against the launch directory and subdirectories are included;
    /// missing or unreadable directories are skipped with a warning. With --bare, CLAUDE.md /
    /// AGENTS.md in these directories are loaded too. List them with `/permissions`.
    #[arg(long, value_name = "DIRECTORIES", num_args = 1..)]
    pub(crate) add_dir: Vec<PathBuf>,
    /// Disable all skills and commands
    #[arg(long, default_value_t = false)]
    pub(crate) disable_slash_commands: bool,
/// Deprecated: interactive mode is now the default. Kept as an alias (Claude Code parity)
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) interactive: bool,
    /// Print the response to stdout and exit (non-interactive); the prompt is the PROMPT arguments followed by stdin when stdin is not a terminal. `--print <value>` deprecated (warning); non-interactive: permission prompts are answered by `--permission-prompt-tool` or denied (`--permission-prompts host`, default); paste collapsing disabled (REQ-201 OQ-4).
    #[arg(short = 'p', long, action = clap::ArgAction::SetTrue)]
    pub(crate) print: bool,
    /// JSON Schema for structured output validation (only works with --print). Example:
    /// {"type":"object","properties":{"name":{"type":"string"}},"required":["name"]}
    #[arg(long, value_name = "SCHEMA")]
    pub(crate) json_schema: Option<String>,
    /// Paste cache directory for folded paste contents (default: ~/.moda/paste-cache).
    /// File 0600 / directory 0700 (REQ-201 FR-201-05, OQ-2).
    #[arg(long)]
    pub(crate) paste_cache_dir: Option<std::path::PathBuf>,
    /// Maximum number of agentic turns (print mode only). Limit precedence: --max-turns >
    /// OMMD_MAX_ITERATIONS env (legacy OMD_MAX_ITERATIONS, deprecated) > default (print mode:
    /// unlimited; interactive: 1000). Interactive mode rejects --max-turns with exit code 2.
    /// The last allowed turn is a wrap-up summary; reaching the limit exits non-zero
    /// (json/stream-json subtype error_max_turns).
    #[arg(long, value_name = "N")]
    pub(crate) max_turns: Option<u32>,
    /// Maximum dollar amount to spend on API calls (only works with --print). Uses a client-side
    /// estimate, which can differ from your bill; the response that reaches the limit still counts.
    #[arg(long, value_name = "AMOUNT", allow_hyphen_values = true)]
    pub(crate) max_budget_usd: Option<String>,
    /// Beta headers to include in API requests (only with -p; comma or space separated)
    #[arg(long, value_name = "BETAS", num_args = 1..)]
    pub(crate) betas: Vec<String>,
    /// Maximum tokens the model may generate (REQ-015).
    #[arg(long, value_name = "N", allow_negative_numbers = true)]
    pub(crate) max_tokens: Option<String>,
    /// Input format (only works with --print): text (default), or stream-json (one JSON user message
    /// per line on stdin, several turns in one session; requires --output-format stream-json)
    #[arg(long, value_name = "FORMAT", default_value = "text")]
    pub(crate) input_format: String,
    /// Output format (only works with --print): text (default), json (single result), or stream-json (JSONL events)
    #[arg(long, value_name = "FORMAT", default_value = "text")]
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
    #[arg(long, overrides_with = "append_system_prompt")]
    pub(crate) append_system_prompt: Option<String>,
    /// Append system prompt text from a file, before the text of --append-system-prompt
    #[arg(long, value_name = "PATH", hide = true, overrides_with = "append_system_prompt_file")]
    pub(crate) append_system_prompt_file: Option<PathBuf>,
    /// Replace the entire system prompt with custom text
    #[arg(long, overrides_with = "system_prompt")]
    pub(crate) system_prompt: Option<String>,
    /// Load system prompt from a file, replacing the default prompt
    #[arg(long, value_name = "PATH", hide = true, overrides_with = "system_prompt_file")]
    pub(crate) system_prompt_file: Option<PathBuf>,
    /// REQ-021: bare mode—minimal environment for scripted calls.
    /// Skip auto-discovery of hooks (except managed hooks, which keep running),
    /// skills, custom commands, subagents, MCP servers (except `--mcp-config`),
    /// auto memory and CLAUDE.md/AGENTS.md. Tools are limited to Bash, Edit and
    /// Read (`--tools` can only narrow further). System prompt is reduced to the
    /// identity line plus `CWD:`/`Date:`. Sets OMMD_SIMPLE=1 and
    /// CLAUDE_CODE_SIMPLE=1 in this process and child processes. Explicitly
    /// provide context via --system-prompt[-file], --append-system-prompt[-file], --add-dir,
    /// --mcp-config, --settings, --agents, --plugin-dir.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) bare: bool,

    /// Download a file from the model endpoint and save to a relative path (format: file_id:relative_path)
    #[arg(long, value_name = "spec", action = clap::ArgAction::Append)]
    pub(crate) file: Vec<String>,

    /// Enable IDE integration mode
    #[arg(long)]
    pub(crate) ide: bool,

    /// Restore the session tagged with a PR number or URL (via --pr), same as --resume. Exits 1 if none is found.
    #[arg(long)]
    pub(crate) from_pr: Option<String>,

    /// Tag the session loaded/created via --session-id with a PR identifier (number or URL)
    #[arg(long, value_name = "PR")]
    pub(crate) pr: Option<String>,

    /// Use a specific session ID (UUID). If it does not exist, a new session is created with that ID.
    #[arg(long, value_name = "UUID")]
    pub(crate) session_id: Option<String>,

    /// 將本會話綁定到指派的任務 ID（例如 SA-060-swe-ommd），而非僅從 cwd 推導。
    /// 與 cwd 推導的 task 不一致時 fail-closed 拒絕（防止 swe-ommd task-mismatch，D-030）。
    #[arg(long, value_name = "TASK_ID")]
    pub(crate) task: Option<String>,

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
    #[arg(short = 'b', long, visible_alias = "bg")]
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

    /// Who answers permission prompts with --print: "host" (--permission-prompt-tool; default) or
    /// "none" (nobody: anything that would prompt is denied automatically; the permission mode
    /// still decides everything else). Deprecated aliases (stderr warning): user (= host),
    /// deny (= none), auto (auto-approve; use --permission-mode bypassPermissions instead).
    /// See the PERMISSIONS section below (ommd --help) for the full semantics.
    #[arg(long, value_name = "TARGET", value_parser = parse_permission_prompts)]
    pub(crate) permission_prompts: Option<PermissionPrompts>,

    /// MCP tool (mcp__<server>__<tool>, server from --mcp-config) that answers permission prompts
    /// with --print; it returns {"behavior":"allow","updatedInput":{..}} or {"behavior":"deny","message":".."}.
    #[arg(long, value_name = "TOOL", value_parser = parse_permission_prompt_tool)]
    pub(crate) permission_prompt_tool: Option<String>,

    /// Permission mode for the agent: default (= manual), acceptEdits, plan, bypassPermissions, dontAsk, auto. Other spellings are deprecated.
    /// See the PERMISSIONS section below (ommd --help) for the full semantics.
    #[arg(long, value_name = "MODE", value_parser = parse_permission_mode)]
    pub(crate) permission_mode: Option<PermissionMode>,

    /// Safe mode：停用自訂項目（AGENTS.md、hooks、plugins、skills、自訂命令與代理、keybindings、自訂輸出樣式、狀態列、MCP 伺服器、自動記憶）；managed 政策、權限規則、模型與其他一般設定照常生效。
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) safe_mode: bool,

    /// REQ-293 AC-293-01：此旗標必須被接受（不可回報 unexpected argument），但不得略過
    /// 資料夾信任對話框；與 `--safe-mode` 同樣，對話框仍照常顯示、預設為 No。
    /// 旗標等同 `--permission-mode bypassPermissions`（走同一條 `apply_gate` 路徑，受
    /// `disableBypassPermissionsMode` 閘門約束，不另開捷徑；見 setup::effective_permission_mode）。
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) dangerously_skip_permissions: bool,

    /// Auto-compact window for this session (REQ-094): tokens (`100000`, `500k`), `N%`, `0` (off), `auto`.
    #[arg(long, value_name = "WINDOW")]
    pub(crate) autocompact: Option<String>,
    /// Path to MCP server config JSON file ({"mcpServers": {...}}). MCP server event subscriptions (beta) are off by default; enable with `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1`.
    #[arg(long, value_name = "PATH")]
    pub(crate) mcp_config: Option<String>,

    /// Only allow MCP servers explicitly listed in --mcp-config; disallow all custom or dynamically loaded MCP servers
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub(crate) strict_mcp_config: bool,

    /// Restricted mode (partial; SA-050 batch 1): removes the built-in `bash` and `webfetch` tools
    /// unless named in --tools; also enabled by OMMD_RESTRICTED=1 or CLAUDE_CODE_RESTRICTED=1.
    /// Not yet restricted: settings sources (user, project, local), file-tool scope. Hooks, plugins
    /// and MCP servers loaded by flags can still run commands. MCP allowedCommands still applies.
    /// Not a security boundary.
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

    /// Trust the current folder for this run only, without asking (for scripts and CI; same as
    /// OMMD_TRUST_WORKSPACE=1). Takes no value and is not saved.
    #[arg(long, global = true, action = clap::ArgAction::SetTrue)]
    pub(crate) trust_workspace: bool,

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

#[cfg(test)]
mod tests;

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
    /// 顯示／設定自動壓縮視窗（REQ-094 / `ommd autocompact`）。
    Autocompact {
        /// 保留比例（`50%`）或 token 數（`100000`、`500k`）；`0` 關閉，`auto` 還原預設；
        /// 省略則顯示目前值，不變更設定。
        #[arg(value_name = "VALUE")]
        value: Option<String>,
    },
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
    Doctor {
        /// 只顯示內建供應商型錄資料的授權全文（REQ-325）。
        #[arg(long)]
        licenses: bool,
    },
    /// 列出可註冊的 hook 事件（REQ-109 AC-109-06；`ommd hooks --help`）。
    Hooks,
    /// Purge local project data (REQ-069).
    Purge(PurgeArgs),
    /// Show a one-line summary of the session's progress (REQ-092).
    Recap,
    /// 重新生成指定的背景會話；未指定 id 則重新生成最後一個會話（REQ-104 FR-104-06；對標 `claude respawn`）。
    Respawn {
        /// Restart every running background session.
        #[arg(long, conflicts_with = "id")]
        all: bool,
        id: Option<String>,
    },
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
    /// 顯示目前的 sandbox 設定（REQ-073）。檔案寫入與網路由沙箱隔離（Linux、WSL2；網路只能經 ommd 的 proxy）；啟用請設 settings 的 sandbox.enabled。
    Sandbox(SandboxArgs),
    /// 設定與查詢 statusLine（REQ-076 / FR-076-05）：`ommd statusline <描述>|delete`。
    #[command(name = "statusline")]
    StatusLine(StatusLineArgs),
    /// 停止指定的背景會話（REQ-104 FR-104-04；對標 `claude stop|kill`）。
    Stop { id: String },
    /// 管理待辦事項（REQ-241）：`ommd todo <list|create|mark_complete|remove>`。
    #[command(subcommand)]
    Todo(TodoCommand),
    /// 本機 moda 多代理程式碼審查（REQ-060；對標 `claude ultrareview`）。
    Ultrareview(crate::commands::ultrareview::UltrareviewArgs),
    /// Vim 編輯模式狀態查詢與會話內切換（REQ-077）。
    Vim(VimArgs),
    /// Session 用量與預估花費（REQ-081）。`/cost` 與 `/stats` 為別名。
    #[command(alias = "cost", alias = "stats")]
    Usage(UsageArgs),
    /// 管理超額用量額度（REQ-081）。非互動模式下不發請求。
    UsageCredits,
}
