**Task ID:** D-124
**PR:** #613 https://github.com/wusung/oh-my-moda/pull/613
**分支：** D-124-swe-20262218
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218
**Head：** 3c822a3f4104479f5ef993fc7c8315d46be90a39
**標題：** D-124: /clear 開始新對話並保留舊會話，新增 /reset、/new
**開立：** task_pr.py 2026-12-23 09:40:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-124
**分支：** D-124-swe-20262218
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-124-swe-20262271.md（第二次修正輪；原單 D-124-swe-20262218.md）
**Commit（`git log --oneline main..HEAD`）：**
- 90cd0d6e8 D-124: 併入 main 解衝突，會話切換與回合進度列並存
- cba15af59 D-124: 併入 main 解衝突，會話切換接上固定底部區
- 03729fc83 D-124: /clear 開始新對話並保留舊會話，新增 /reset、/new

## 本次修正與原因

退回原因是再次與 main 衝突：SA-210 第二輪（進度列與完成列）合入後，`goal_loop.rs` 同一位置兩邊各有新增。以 `git merge main` 解決：

- `goal_loop.rs`：本分支的 `set_session` 與 main 的 `Next` 全部保留，邏輯不變。
- 已檢查 main 新增的狀態是否需要隨會話切換：`turn_status`、`stream_status` 每回合重設；`Agent.mcp` 是 MCP 連線，切換後保留。都不需加進 `Switch::activate`。

前一輪（固定底部區合入後的衝突）：`interactive.rs` 改用 `repl_bottom_prompt` 並取目前會話的 ID 與名稱；`statusline.rs` 讀 `rt.info` 前先取鎖；新增測試 `fixed_bar_follows_the_new_conversation`。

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

- `cargo check --workspace --tests` 通過；`module_lint.py` OK。clippy 未在本機執行，由 CI 判定。
- `cargo test --workspace --no-fail-fast`（分兩組加 doc test，涵蓋全部測試檔）：2348 passed、1 failed、4 ignored。D-124 的測試全部通過。
- 失敗的 1 項是 `commands::plugin::install::tests::install_command_exit_one_sets_command_failed`，間歇發生：整個 `ommd` 測試執行檔另外重跑 3 次，1 次同樣失敗、2 次 340 項全過。相關檔案與 main 相同，屬 D-129（mcp 測試切換行程 cwd，`sh` 印出 `getcwd() failed`），未在本單修改。

## 注意

- 有 active goal 時，`/clear` 會在舊會話檔附加一筆 goal cleared 事件（FR-091-06 既有行為）。

**2026-12-23 更新：** 併入含 #679 的 main，取得測試編譯修正；沒有衝突，沒有改動本任務的程式碼。本機只跑 module_lint，編譯與測試由 CI 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

併 main 解衝突：`interactive.rs` 兩個模組都保留；`docs/usage.md` 移除已不成立的 d／w／r 與 `/clear` 限制；`module-baseline.json` 取兩邊較小值。
