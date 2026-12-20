**Task ID:** D-063
**PR:** #499 https://github.com/wusung/oh-my-moda/pull/499
**分支：** D-063-swe-20261979
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-063-swe-20261979
**Head：** 320ba90a032e927361328a32ce0d9d3c21ac1101
**標題：** D-063: 注入 TodoWrite session context 並匯出 OMMD_SESSION_ID 給工具子程序
**開立：** task_pr.py 2026-12-20 13:26:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
`OMMD_SESSION_ID` 沒有任何寫入者：todowrite 未注入 context 時從行程環境取值，在互動與 `-p` 下每次都失敗；會話內經 Bash 跑 `ommd usage` 也拿不到目前會話。

## 修法
- 新增 `crates/oh-my-moda-agent/src/session_binding.rs`：`Agent::bind_session(sessions_dir, &id)` 把已登記的 `todowrite` 換成 `TodoWrite::with_context(TodoContext{..})`、`bash` 換成 `BashTool::with_session_id(id)`。只替換既有項目，不新增工具。
- `BashTool` 以 `Command::env("OMMD_SESSION_ID", id)` 匯出給子程序，未用 `std::env::set_var`。
- `oh-my-moda-cli/src/session_helpers.rs::attach_history` 是互動、`-p`、resume／continue、`/teleport` 載入會話的共用點，在這裡呼叫 `bind_session`。
- `agent.rs` 已 800 行，本 PR 沒有改它；`tool/builtin.rs` 在 main 不存在，統一登記需要另開純搬移單。

## 測試
`crates/oh-my-moda-agent/tests/d063_session_binding.rs`（5 項）：with_context 不需環境變數即寫入 todos；bash 子程序 env 等於綁定的 session id；未綁定時不匯出；Agent::bind_session 換掉 todowrite／bash；不新增未登記的工具。
本機 `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：passed=1587 failed=0。前兩輪各有 1 個與本改動無關的負載不穩定測試，單獨重跑都通過。module_lint OK。

## 實測（假 HOME＋moda_env.py，`-p --permission-prompts auto`）
- Bash `printenv OMMD_SESSION_ID` → `f8596d20-cb95-4613-b36c-1e543ec0c051`，等於 sessions 目錄的新檔名。
- todowrite create `d063-live-todo` → 該 session 的 `.todos` 有這一項。
- 對照部署版 ommd 同一個指令 → `EMPTY`（可重現修正前的缺陷）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #499 d7b94808ee5ccbdff6368c14b97e3d8b6f27b89f（pr_merge.py）
