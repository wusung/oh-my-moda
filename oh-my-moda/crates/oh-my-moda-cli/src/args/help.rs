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
                                       ommd has NO sandbox. Path isolation only
                                       blocks writes into other linked worktrees
                                       of the same repository, and only when the
                                       cwd is a linked git worktree or an
                                       EnterWorktree session is active; with auto prompts,
                                       reads outside the cwd (including ~/.config/
                                       credential paths) are auto-approved and NOT
                                       protected.
                                       NOTE: ommd auto != CC auto — ommd has
                                       NO classifier safety net; it approves
                                       unconditionally (modulo deny rules).
    ommd --permission-prompts deny   ~ CC dontAsk: never prompt; unmatched
                                       calls are denied.

  Reads outside the working directories (D-067, Claude Code parity):
  - Under manual (default), acceptEdits and plan, Read/Glob/Grep run without
    a prompt only inside the working directories (cwd + settings
    permissions.additionalDirectories). Reads outside them require approval:
    "ommd requested permissions to read from <path>, but you haven't granted
    it yet." Under `--print` (no prompt handler) such reads are denied.
  - auto and bypassPermissions allow reads outside the working directories;
    dontAsk denies them unless an allow rule matches.
  - An allow rule such as `Read(/etc/**)` grants the read; deny rules still win.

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
PLAN MODE (REQ-203)

  Plan mode lets the model research and propose a plan before editing.
  - Enter: `--permission-mode plan`, `permissions.mode: "plan"` in settings,
    the `/plan` slash command (toggles plan <-> manual), or the model's
    EnterPlanMode tool.
  - In plan mode read-only tools (Read/Glob/Grep) run normally inside the
    working directories (reads outside them require approval); Write/Edit and
    non-read-only Bash return a plan placeholder and do not modify files.
  - The model submits its plan with the ExitPlanMode tool (tool_input
    {"plan": string}; hook matcher `ExitPlanMode`). The plan is written to
    `permissions.plansDirectory` (default ~/.moda/plans, dir 0700 / file 0600)
    as <session-id>-<seq>.md, then the approval menu offers accept-auto /
    accept-manual / keep-planning. Approval switches the permission mode.
  - Non-interactive (`-p` / `--print`, no TTY): ExitPlanMode shows no
    approval menu and does not block; the plan stays in plan mode and is
    returned to the model as the tool result.
  - Shift+Tab mode cycling is not supported (AC-203-07); use `/plan` or
    `--permission-mode plan` instead.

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
