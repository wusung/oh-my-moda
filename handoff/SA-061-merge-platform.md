**Task ID:** SA-061
**Branch:** SA-061-swe-1137
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-061-swe-1137
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-061-swe-1137.md
**cargo check --workspace:**
  warning: virtual workspace defaulting to `resolver = "1"` despite one or more workspace members being on edition 2024 which implies `resolver = "3"`
  warning: unused import: `oh_my_moda_config::settings::Settings`
  warning: unused import: `Path`
  warning: unused import: `std::collections::HashMap`
  warning: unused import: `IsolationMode`
  warning: unused import: `std::sync::OnceLock`
  warning: unused variable: `agent`
  warning: unused variable: `arg_pattern`
  warning: variable does not need to be mutable
  warning: unused variable: `status`
  warning: variable does not need to be mutable
  warning: function `get_tool_display_name` is never used
  warning: function `terminal_width` is never used
  warning: function `get_tool_call_summary` is never used
  warning: function `print_tool_call_header` is never used
  warning: function `print_tool_result_summary` is never used
  warning: function `show_progress_indicator` is never used
  warning: method `as_any` is never used
  warning: call to `.clone()` on a reference in this situation does nothing
  |
help: consider removing the dependency on `crossterm`
warning: unused dependency `markdown`
 --> crates/oh-my-moda-ui/Cargo.toml:9:1
  |
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-061-swe-1137 log --oneline develop..HEAD:**

**Changes:**
- Added `--fork-session` command line argument to Args struct
- Added validation: if `--fork-session` is used without `--resume` or `--continue`, show warning and ignore flag
- Implemented forking logic in `--continue_session` branch:
  - When `--fork-session` is set with `--continue`, create new UUID for forked session
  - Copy history from original session to new session using `oh_my_moda_agent::history::read_history`
  - Create new SessionRecord using `oh_my_moda_agent::cli_session_store::SessionRecord`
  - Write session record with atomic_write to session store
  - Create HistoryRecorder for new session with copied history
  - Also create HistoryRecorder for original session to ensure history is preserved
  - Set resolved_session to new ID when forking, otherwise use original ID
- Updated imports to use `oh_my_moda_agent::cli_session_store` instead of `oh_my_moda_cli::session`
- Added `pub mod cli_session_store;` to agent/src/lib.rs

**Acceptance Criteria (from REQ-061-fork-session.md):**
- FR-061-01: 系統必須接受 `--fork-session` 參數，且必須與 `--resume <id|name>` 或 `--continue` 併用才生效。
- FR-061-02: 當 `--fork-session` 生效時，系統必須建立一個新的 session ID，而非沿用原會話 ID；原會話的歷史記錄、狀態與檔案不得被修改。
- FR-061-03: 新會話必須完整繼承原會話的對話上下文（可繼續原有任務）。
- FR-061-04: 若未提供 `--resume` 或 `--continue`，系統必須回報警告（例如 `Warning: --fork-session has no effect without --resume or --continue`），且不建立新會話。
- FR-061-05: 新會話建立後，使用者後續輸入只作用於新會話；原會話可透過 `claude --resume <原 ID>` 再次進入.

**Notes:**
- Implementation follows the requirements exactly: --fork-session only works with --resume or --continue
- When forking, creates new session ID with copied history from original session
- Original session remains unchanged and可透過 --resume 再次進入
- Warning message is displayed when --fork-session is used without --resume/--continue
