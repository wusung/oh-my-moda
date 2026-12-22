**Task ID:** D-124
**PR:** #613 https://github.com/wusung/oh-my-moda/pull/613
**分支：** D-124-swe-20262218
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218
**Head：** cba15af59f77779f72d8339313bca4b9567c5e45
**標題：** D-124: /clear 開始新對話並保留舊會話，新增 /reset、/new
**開立：** task_pr.py 2026-12-23 01:37:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-124
**分支：** D-124-swe-20262218
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-124-swe-20262251.md（修正輪；原單 D-124-swe-20262218.md）
**Commit（`git log --oneline main..HEAD`）：**
- cba15af59 D-124: 併入 main 解衝突，會話切換接上固定底部區
- 03729fc83 D-124: /clear 開始新對話並保留舊會話，新增 /reset、/new

## 本次修正與原因

退回原因是與 main 衝突（SA-210 固定底部區先合入）。以 `git merge main` 解決：

- `interactive.rs`：採用 main 的 `repl_bottom_prompt`，會話 ID 與名稱改取目前會話（`current`），切換後提示框顯示新會話的名稱。
- `statusline.rs`：git 沒有標示的衝突。main 新增的預設狀態列直接讀 `rt.info`，本分支已把它改為 `Mutex`，改為先取鎖。
- `module-baseline.json`：`interactive_loop` 為 214 行（main 為 225）。
- 新增測試 `fixed_bar_follows_the_new_conversation`：原有的 PTY 測試終端大小為 0×0，只涵蓋逐行輸出；這項涵蓋固定底部區啟用時的 `/clear` 與 `/resume`。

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

## 驗收條件

1. `/clear` 後的請求不含先前對話。
2. 舊會話可用 `--resume` 與互動 `/resume` 續接，之後的訊息寫進舊會話檔。
3. 兩段對話存在不同會話檔，舊檔內容不變（`<name>` 只改名稱）。
4. `/reset`、`/new` 與 `/clear` 同效；`/clear <name>` 為舊對話命名。
5. `/clear` 後 `/usage` 歸零，`/goal` 顯示沒有設定。
6. `/clear` 後 `OMMD_SESSION_ID` 與 hook 的 `session_id` 是新 ID。
7. 建立新會話失敗時留在原會話並顯示錯誤。

各條都有 PTY 測試：`d124_clear_new_session.rs`（5 項）、`d124_clear_state.rs`（10 項）。

## 驗證

- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：2195 passed、0 failed、2 ignored。
- 測試期間 main 又合入 D-117；`git merge-tree` 確認無衝突，合併後的組合未在本機重跑，由 CI 判定。
- `module_lint.py` OK。clippy 未在本機執行，由 CI 判定。

## 注意

- 有 active goal 時，`/clear` 會在舊會話檔附加一筆 goal cleared 事件（FR-091-06 既有行為）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
