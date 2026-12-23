**Task ID:** D-138
**PR:** #634 https://github.com/wusung/oh-my-moda/pull/634
**分支：** D-138-swe-20262240
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-138-swe-20262240
**Head：** d9cd7bcdbb932576b9dfec094ab680683fe62303
**標題：** D-138: -p 執行 /code-review 前景審查
**開立：** task_pr.py 2026-12-23 00:27:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`ommd -p "/code-review"` 原本把字串當成一般訊息送給主模型並 exit 0，CI 會誤以為已審查。現在會在前景執行審查，完成後才輸出 findings 並結束，不呼叫主模型（REQ-276 AC-276-14）。

## 行為變更
- `-p` 的 prompt 以 `/code-review` 或 `/review` 開頭時執行審查，含 `ultra`、level、target、flags；參數與 stdin 都適用。
- 結束碼：審查完成為 0（**有 findings 也是 0**）；審查失敗或參數錯誤為 1，原因寫到 stderr。
- `json`：結果放在 `result`，失敗時 `is_error: true`。
- `stream-json`：`init` → `task_started` → `task_notification`（`completed`／`failed`）→ `result`。參數錯誤時沒有 task 事件。
- 加上 `--disable-slash-commands` 時不審查，維持原文送模型。
- 其他斜線指令的 `-p` 行為不變，互動模式不變。

## 實作
- `slash_commands/registry.rs`：斜線指令判定表，互動分派與 `-p` 共用（REQ-296 NFR-296-02）。單元測試會檢查 `slash_commands.rs` 的分派分支都已登記。
- `commands/default/print_code_review.rs`：直接 await 既有的 `code_review::command::run`，不使用背景佇列。
- `default.rs` 只加呼叫；為了不超過 lint 基準，把一個 `match` 分支縮成一行，行為不變。

## 已知限制
- 審查的 token 數目前取不到（D-139），所以 `usage`、`total_cost_usd` 為 0，沒有填估計值。
- `task_started.prompt` 是使用者輸入的指令，不是審查 subagent 的完整指示。

## 測試
- 新增 `d138_print_code_review`：修正前 10 failed／3 passed，修正後 13 passed。
- `cargo check --workspace --tests` 通過；`module_lint` OK。
- 全工作區測試（分 lib/bins、整合、doc 三組執行）：2118 passed、0 failed。前一次在高負載下有 3 項失敗（`d018_input_echo` 2 項、plugin install 1 項），單獨重跑與這次全套都通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #634 8841a2231b306291f15bf42da4abfd29ccbc413c（pr_merge.py）
