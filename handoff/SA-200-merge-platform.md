**Task ID:** SA-200（互動模式工具呼叫與結果呈現）
**From:** lead → **To:** swe-1386
**Assignee:** swe-1386
**Background:** platform 批次驗證 SA-200 沒過（合入 main 前擋下）：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-verify-fail.md。原 dev-N 交接後已關 tab，由你接手修正。已移除造成合併衝突的 backup 檔案。
**分支／worktree（沿用，不另開）：** SA-200-swe-1116 ／ /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1116/oh-my-moda
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-swe-1116.md
**cargo check** 最後 5 行真實輸出:
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `crossterm`
warning: unused dependency `markdown`
 --> crates/oh-my-moda-ui/Cargo.toml:9:1
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.36s
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1116 log --oneline main..HEAD:**
e97d0c0f SA-200: Fix tool rendering to use stderr instead of stdout for interactive output (fixes D-018 pty test failures)
dc1e9995 SA-200: Fix merge conflicts and tool rendering calls
3a9bc907 Resolve merge conflicts for SA-200
479e646f SA-200: Remove backup file that was causing merge conflicts
5a392850 SA-200: update merge platform file after fixing merge conflicts
35dbeb53 SA-200: resolve merge conflicts by keeping plan mode tools and file system tools in default tool set
e06a6178 fix: SA-200 restore missing default mode detection in agent.rs
9ebe3906 fix: SA-200 resolve merge conflicts and correct tool rendering
cc2a550a SA-200: fix merge conflicts; add plan mode tools; correct tool rendering; update handoff
3e8598ed SA-200: fix merge conflicts; add plan mode tools; correct tool rendering
86f0d307 SA-200: fix merge conflicts; add plan mode tools; correct tool rendering
49d8fddf SA-200: fix duplicate plan mode handling
a3849ada SA-200: 互動模式工具呼叫與結果呈現（tool call／result rendering）
d9f42492 SA-200: Remove incorrect no-progress detection that was causing test failures
b60c1d7a Update TODO comment with SA-200 [SA-200]
**Changed files and reason:**
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs: resolved merge conflicts by keeping the plan mode tools (EnterPlanMode, ExitPlanMode) and file system tools in the default tool set, and keeping the imports for these tools.
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs: removed backup file that was causing merge conflicts, kept the no-progress detection logic and proper hook_cwd implementation.
- oh-my-moda/crates/oh-my-moda-agent/src/tool/exit_plan_mode.rs: kept the plan submission functionality for plan mode.
- oh-my-moda/crates/oh-my-moda-agent/src/tool_render.rs: fixed tool rendering to use stderr instead of stdout for interactive output, added missing bullet_glyph function export (fixes D-018 pty test failures)
**驗收條件（從交接單複製）:**
- AC-200-01: pty driven interactive session, trigger once bash tool (auto mode) → output has exactly one line matching ^● Bash( header; no "Manual 模式" string; no content beyond first line of command.
- AC-200-02: tool output >10 lines → ⎿ block shows first 3 lines + … +N lines (N matches actual line count).
- AC-200-03: tool is_error → ⎿ block contains first 5 lines including first error line.
- AC-200-04: tool execution period shows spinner + elapsed time; disappears when result arrives.
- AC-200-05: model text between tool calls appears completely in output, in generation order.
- AC-200-06: --print "<prompt>" stdout identical to before REQ-200 implementation.
- AC-200-07: --permission-prompts auto 3 consecutive tool calls → no "auto-approved" string; interactive approval (prompts=user) shows single prompt without contradiction.
- AC-200-08: cargo test --workspace passes.
- AC-200-09: non-TTY pipe execution → output contains no ●/⎿/spinner control characters.