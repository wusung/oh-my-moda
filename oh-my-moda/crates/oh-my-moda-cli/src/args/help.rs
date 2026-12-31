/// 長版說明：權限模型（SA-153 / REQ-153）。
/// 內容與 README「Permissions」一節及 docs/sandbox-settings-draft.md 保持一致。
pub(crate) const AFTER_LONG_HELP: &str = r#"PERMISSIONS (SA-153 / REQ-153)

  --permission-prompts and the permission mode are two ORTHOGONAL axes:
    - --permission-mode / permissions.defaultMode selects the policy matrix
      (default / acceptEdits / plan / auto / dontAsk / bypassPermissions):
      it decides WHETHER a tool call needs a prompt.
    - --permission-prompts selects WHO answers a prompt with --print
      (Claude Code values, REQ-043):
        host (default)  --permission-prompt-tool answers; with no handler,
                        anything that would prompt is denied ("needs approval").
        none            nobody answers: anything that would prompt is denied
                        automatically; the prompt tool is never consulted.
      Interactive sessions: the user answers prompts in the terminal.
    Neither axis implies the other: calls the mode already allows still run
    under `none` (e.g. --permission-mode bypassPermissions), and deny rules
    always win (deny > ask > allow).

  --permission-prompt-tool mcp__<server>__<tool>   (--print, server from
    --mcp-config) receives {tool_name, input, tool_use_id} and returns
    {"behavior":"allow","updatedInput":{...}} or
    {"behavior":"deny","message":"..."} (message becomes the tool_result).

  Deprecated --permission-prompts values (stderr warning; removed in a later
  minor release):
    user  -> use `host` (or omit the flag)
    deny  -> use `none`
    auto  -> use `--permission-mode bypassPermissions` (auto-approves ALL
             prompted calls except deny rules; readable paths outside the cwd,
             including ~/.config/ credential paths, are NOT protected, even
             with sandbox.enabled). Not related to `--permission-mode auto`.

  Read/Glob/Grep (ReadOnly) working-directory boundary (D-067):
    - default (manual) / acceptEdits: automatically allowed only when the target
      path is inside the cwd, --add-dir, or permissions.additionalDirectories;
      outside that range a per-call prompt is issued (CC parity: reading outside
      cwd requires approval).
    - plan: same boundary; ReadOnly tools outside the range require approval.
    - auto: ReadOnly outside cwd remains allowed (REQ-289 OQ-5; ommd auto !=
      CC auto). Deny rules always win in every mode.

  Permission decision order: deny rules > ask rules > allow rules > mode default.
  - deny rules always win, including under bypassPermissions.
  - ask rules: interactive -> prompt; non-interactive -> deny.
  - Settings parse failure is fail-closed: permissions-related calls are
    denied (interactive sessions fall back to per-call prompts).

  KNOWN LIMITATION (FR-153-06, deferred to M3): composite commands are NOT
  split. A rule like `Bash(git stash)` can be bypassed with `cd x && git stash`.
  Do NOT treat ommd deny rules as a hard boundary for composite commands.

  By default a permitted Bash call runs with your full user privileges. Set
  sandbox.enabled to true (Linux/WSL2, needs bubblewrap) to have the
  OS limit file writes. Network access is isolated: commands reach the network
  only through ommd's proxy. See `ommd sandbox`.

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
  - Lifecycle: kept when the session exits, and cleared together with
    session data by the retention sweep (`cleanupPeriodDays`, default 30).
    A scratchpad with no session data is cleared once nothing in it has been
    modified for that long. `ommd purge` does not delete scratchpads.
    OS /tmp cleanup may remove it earlier (documented limitation, not a defect).
  - Do not keep deliverables here: have the model write them to the project.
  - OMMD_TMPDIR overrides the root. If the root is not writable, or a directory
    in the path is a symlink or owned by another user, ommd prints one warning
    and the session continues without a scratchpad.
  - Hooks: PreToolUse/PostToolUse/PostToolUseFailure/Stop stdin JSON includes
    "scratchpad_dir"; Bash tool subprocesses get OMMD_SCRATCHPAD_DIR=<path>.
  - `--bare`: omits the scratchpad notice from the system prompt only; the
    mechanism (directory, env, hook field, permission exemption) still runs.
    The model does not know the path in this mode: give it in your own prompt,
    or have commands read OMMD_SCRATCHPAD_DIR.

PLAN MODE (REQ-203)

  Plan mode lets the model research and propose a plan before editing.
  - Enter: `--permission-mode plan`, `permissions.defaultMode: "plan"`,
    the `/plan` slash command (toggles plan <-> manual), or the model's
    EnterPlanMode tool.
  - In plan mode read-only tools (Read/Glob/Grep) run normally; Write/Edit in an
    interactive session ask the user before running (answer Yes/No); `allow` rules
    and PreToolUse `allow` still require asking, they are not auto-approved. With
    `-p` or no TTY they are refused and do not modify files. Non-read-only Bash
    returns a plan placeholder and does not modify files.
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
  positional arguments followed by stdin (when stdin is not a terminal) and the
  response is printed to stdout.

  -p / --print is a boolean flag. The legacy form `--print <value>` still
  works but is DEPRECATED: it prints a warning on stderr and will be removed
  in 0.3.0. Use `ommd -p "<prompt>"` instead.

  --output-format <text|json|stream-json>   (default: text)
      text        plain answer text (default)
      json        a single JSON object on stdout: result, session_id,
                  is_error, subtype, num_turns, duration_ms, usage, ...
      stream-json newline-delimited JSON events: system (init) ->
                  assistant/user/stream_event* -> result (final).

  --input-format <text|stream-json>   (default: text)
      stream-json reads one JSON message per line from stdin until it closes:
          {"type":"user","message":{"role":"user","content":"..."}}
      All messages belong to one session. Each turn prints system (init) ->
      events -> result. Messages that arrive while a turn is running are joined
      into the next turn (or into the running turn, after its tool calls).
      Positional arguments are ignored. Requires --output-format stream-json.
      The exit code reflects the last turn.

  --include-partial-messages
      Also emit raw SSE stream_event events. Only valid with
      --output-format stream-json; otherwise exits with code 2.
      Sent stream_event events cannot be withdrawn. A resent stream starts
      with a new message_start; a previous message without message_stop is
      void and consumers must discard it.

  NOTE (--print default & answer trustworthiness):
  With the default `--permission-prompts host` and no --permission-prompt-tool,
  tool calls that need approval are rejected without prompting; the model may still emit an answer, but it may be UNVERIFIED
  by any tool. `--output-format json` and `--output-format stream-json` carry
  `permission_denials` in the result (every denied tool call, with `tool_name`,
  `tool_use_id`, `tool_input`, `decision_reason_type`) and `permission_denied`
  system events in stream-json; the result array is the authoritative record.
  Denials also appear as human-readable text on stderr. The model's answer may
  still be UNVERIFIED by any tool.

  Environment: OMMD_NONINTERACTIVE=1 is set in the environment of the
  non-interactive run (visible to tool subprocesses).
"#;
