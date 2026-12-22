**Task ID:** D-124
**PR:** #613 https://github.com/wusung/oh-my-moda/pull/613
**分支：** D-124-swe-20262218
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218
**Head：** 03729fc83dc4a06411b9bb9bd9633985c89cac24
**標題：** D-124: /clear 開始新對話並保留舊會話，新增 /reset、/new
**開立：** task_pr.py 2026-12-22 21:56:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-124
**分支：** D-124-swe-20262218
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-124-swe-20262218.md
**Commit：** 03729fc83 D-124: /clear 開始新對話並保留舊會話，新增 /reset、/new

## 問題

互動 `/clear` 只清畫面，下一則請求仍帶著先前全部對話。根因是會話 ID 在 `interactive_loop` 內不可變，啟動時分送多處；`/resume` 與 `/teleport` 只換對話紀錄，`/usage`、recap、狀態列、scratchpad 仍用啟動時的 ID。

## 做法

- 新增 `interactive/session_switch.rs`：`/clear`、`/reset`、`/new`、`/resume`、`/teleport` 都經 `Switch::activate` 一次切換所有每會話狀態。
- 新會話建立並命名成功後才切換；失敗時移除新記錄、顯示錯誤、留在原會話。
- `Agent` 記住目前會話 ID，供 hook payload 與分類器使用；新增 `unbind_session` 清掉前一段對話的狀態。
- 背景審查記錄開始時的對話；對話已切換時，結果標為 `detached`。

## 行為變更

- `/clear [name]`（別名 `/reset`、`/new`）以空的上下文開始新會話；舊會話保留，可用 `/resume` 或 `--resume` 續接。`<name>` 為舊會話命名；不帶參數時新會話沿用原名稱（對齊 Claude Code）。
- `/clear` 後 `/usage`、`/context`、狀態列與 goal 歸零或清除；`/model`、權限模式、plugin、skill、MCP 連線、執行中的 subagent 保留。
- 切換前開始的背景 `/code-review` 結果只顯示在畫面上，不送進新對話。
- PreToolUse／Stop hook 的 `session_id` 改為真正的會話 ID（原本每回合隨機產生），`-p` 也適用。
- 互動 `/context` 改以目前對話計算，不再取最近使用的會話。
- 互動 `/resume` 後，提示列顯示該會話的名稱。

## 驗證

- 新增 14 項 PTY 測試（本機 stub、暫存目錄）；先寫的 5 項在修正前全部失敗。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：2091 passed、0 failed、1 ignored。
- `module_lint.py` OK；`interactive_loop` 230 → 219 行，基準已下修。
- clippy 未在本機執行，由 CI 判定。

## 注意

- PR #598 也改 `interactive.rs`，後合入者需以 `git merge main` 解衝突。
- 有 active goal 時，`/clear` 會在舊會話檔附加一筆 goal cleared 事件（FR-091-06 既有行為）。
