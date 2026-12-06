**Task ID:** SA-061
**Branch:** SA-061-swe-1129
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-061-swe-1129/oh-my-moda
**Original Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-061-swe-1129.md
**cargo check output (last 5 lines):**
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
**Git log (develop..HEAD):**
c035d40 SA-061: Implement --fork-session flag with --resume/--continue support Co-Authored-By: Claude Code <noreply@anthropic.com>
**Changed files and reason:**
oh-my-moda/main.rs: Implement --fork-session flag with --resume/--continue support
**Acceptance Criteria (copied from handoff):**
1. 系統必須接受 `--fork-session` 參數，且必須與 `--resume <id|name>` 或 `--continue` 併用才生效。
2. 當 `--fork-session` 生效時，系統必須建立一個新的 session ID，而非沿用原會話 ID；原會話的歷史記錄、狀態與檔案不得被修改。
3. 新會話必須完整繼承原會話的對話上下文（可繼續原有任務）。
4. 若未提供 `--resume` 或 `--continue`，系統必須回報警告（例如 `Warning: --fork-session has no effect without --resume or --continue`），且不建立新會話。
5. 新會話建立後，使用者後續輸入只作用於新會話；原會話可透過 `claude --resume <原 ID>` 再次進入.
