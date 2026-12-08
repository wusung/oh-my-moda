**Task ID:** SA-200（互動模式工具呼叫與結果呈現）
**From:** lead → **To:** swe-1342
**Assignee:** swe-1342
**Background:** platform 批次驗證 SA-200 沒過（合入 main 前擋下）：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-verify-fail.md。原 dev-N 交接後已關 tab，由你接手修正。
**分支／worktree（沿用，不另開）：** SA-200-swe-1116 ／ /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1116
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-swe-1116.md
**cargo check** 最後 5 行真實輸出:
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.47s
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-1116 log --oneline main..HEAD:**
d9f42492 SA-200: Remove incorrect no-progress detection that was causing test failures
b60c1d7a Update TODO comment with SA-200 [SA-200]
**Changed files and reason:**
- crates/oh-my-moda-agent/src/loop_.rs: implement FR-200-01~07 (tool call header, result summary, progress indicator, permission minimization, language consistency, -p unaffected); added plan mode handling to prevent tool execution in plan mode (fix for merge conflict)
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
