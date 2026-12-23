**Task ID:** D-124
**PR:** #613 https://github.com/wusung/oh-my-moda/pull/613
**分支：** D-124-swe-20262218
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218
**Head：** 6506c5a92eb4c84b02b4ced55718a0352245a1fc
**標題：** D-124: /clear 開始新對話並保留舊會話，新增 /reset、/new
**開立：** task_pr.py 2026-12-23 12:01:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-124
**分支：** D-124-swe-20262218
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-124-swe-20262218
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-124-swe-20262306.md（修正輪；原單 D-124-swe-20262218.md）
**Commit（`git log --oneline --first-parent main..HEAD`）：**
- 6506c5a92 D-124: 併入 main 解衝突，斜線指令判定表補上 /new、/reset
- e3f354735 D-124: 併入 main 解衝突，前一段對話的審查結果也過濾終端控制字元
- 3c822a3f4 D-124: 併入 main（含 #679 的測試編譯修正）
- c02620340 D-124: 併入 main，保留 usage_view（REQ-081）與 session_switch，更新用量限制說明
- 90cd0d6e8 D-124: 併入 main 解衝突，會話切換與回合進度列並存
- cba15af59 D-124: 併入 main 解衝突，會話切換接上固定底部區
- 03729fc83 D-124: /clear 開始新對話並保留舊會話，新增 /reset、/new

## 本次修正與原因

退回原因是與 main 衝突。以 `git merge main` 解決，並補上 main 新規則對本任務程式碼的要求：

- `background_review.rs`（與 D-181 衝突）：切換對話後才完成的審查結果，原本走另一個未過濾的 `println!`。兩種情況改用同一個輸出，都經 `for_stdout` 移除終端控制字元。測試的 stub 回覆加入 OSC 序列；暫時拿掉過濾時測試會失敗。
- `slash_commands/registry.rs`（與 D-138 的語意衝突，git 沒有標示）：斜線指令改以判定表為準，補上 `/new`、`/reset`。
- `module-baseline.json`：`interactive_loop` 下修為 213。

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

各條都有 PTY 測試：`d124_clear_new_session.rs`、`d124_clear_state.rs`。

## 驗證

- `cargo check --workspace --tests` 通過；`module_lint.py` OK。clippy 未在本機執行，由 CI 判定。
- `cargo test --workspace --no-fail-fast`（分 `oh-my-moda-cli` 與其餘 crate 兩組）：2913 passed、2 failed、4 ignored。D-124 的測試全部通過。
- 失敗的 2 項是 `sa201_paste_collapse` 的 `sa201_non_bracketed_paste_5_lines_submitted_once` 與 `sa201_cache_lost_placeholder_removed_and_notified`。其中一項的紀錄是 10 秒內沒有出現提示列、輸出為空；當時本機 load 約 30～40（12 核）。同一份程式碼重跑 6 次，每次 4 項全過；測試檔與 main 相同。判斷為負載造成的啟動逾時，未修改該測試。

## 注意

- 有 active goal 時，`/clear` 會在舊會話檔附加一筆 goal cleared 事件（FR-091-06 既有行為）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #613 6eed8f740c8d68862581c64502b0ea97b40333c2（pr_merge.py）
