**Task ID:** SA-210
**PR:** #653 https://github.com/wusung/oh-my-moda/pull/653
**分支：** SA-210-swe-20262246
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262246
**Head：** daf3141f140dd93fd1433d70dd93f4955495260b
**標題：** SA-210: 進度列與完成列改為 Claude Code 格式，啟動不再列建議
**開立：** task_pr.py 2026-12-23 04:07:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-210（REQ-207 FR-207-05／06／07、REQ-249 FR-249-04）
**分支：** SA-210-swe-20262246
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262246
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20262246.md

互動模式的進度列與完成列改成 Claude Code 的格式，並移除啟動時的建議清單。補完 PR #598 沒有包含的三項。

## 行為變更

- **進度列：** 由固定的 `✻ Thinking…` 改為 `<符號> <動詞>… (12s · ↓ 635 tokens)`。收到模型回應前只有符號與動詞；thinking 時加註 `thinking`、`still thinking` 等，結束後顯示 `thought for Ns` 約 2 秒。
- **完成列：** 回合正常完成後印 `✻ <動詞過去式> for 36s · done 9:54 PM`。一次送出只印一列，`/goal` 自動接續也算同一回合；中斷或 API 錯誤的回合不印。
- **新設定 `showTurnDuration`：** 預設 `true`，設為 `false` 不印完成列。
- **建議清單：** 啟動時與空白 Enter 後都不再印出。
- **`/goal` 評估期間：** 進度列會保留，原本會消失。
- `-p` 與管線輸入的輸出不變，送給模型的內容不變。

## token 數的估算

訊息進行中以已收到的字元數 ÷ 4 估算（文字、thinking、工具參數），訊息結束後改用端點回報的 `usage`。同一回合內數字不會變小；估算偏高時維持原數字。

## 改動的檔案與原因

- `agent/src/stream_status.rs`（新）：記錄串流狀態，由互動主迴圈寫入、底部區讀取；`loop_.rs` 改為呼叫它。subagent、分類器、`/goal` 評估器不計入。
- `cli/src/turn_status.rs`、`turn_status/`（新）：進度列與完成列的格式、動詞清單、回合計時。取代已刪除的 `bottom_bar/progress.rs`。
- `config/src/show_turn_duration.rs`（新）：讀取 `showTurnDuration`。
- `cli/src/interactive.rs`、`interactive/goal_loop.rs`、`turn_interrupt.rs`、`bottom_bar.rs`：接上新模組，以一次送出為一個回合。
- `cli/src/welcome.rs`、`agent/src/agent.rs`：刪除建議清單與已無使用者的 `generate_suggestions`。
- 測試：新增 `tests/sa210_turn_status.rs`；`sa210_fixed_bar.rs`、`SA-210.sh` 與單元測試改驗新格式。
- 文件：`docs/usage.md`、`oh-my-moda/docs/notes/swe/SA-210.md`。

## Commit（`git log --oneline main..HEAD`，略去由 main 帶入者）

- `3448fba62` SA-210: 進度列與完成列改為 Claude Code 格式，啟動不再列建議
- `daf3141f1` SA-210: 併入 main，解 bottom_bar.rs 與 SA-255.sh 衝突

## 驗收條件

- **AC-207-05：** `progress_row_follows_the_stream`、`thinking_note_appears_and_expires`、`tool_turn_keeps_progress_and_prints_one_done_line`；時間切換點由 `turn_status/tests.rs`、`stream_status/tests.rs` 驗證。
- **AC-207-06：** `done_line_for_instant_and_short_turns`、`goal_rounds_count_as_one_turn`、`interrupted_and_failed_turns_print_no_done_line`、`show_turn_duration_false_hides_the_line`、`small_terminal_still_prints_the_done_line`、`piped_input_prints_no_done_line`。10 秒與 65 秒回合只以單元測試驗格式，沒有端到端實跑。
- **AC-207-11：** `sa210_fixed_bar.rs` 的 `ac2_ac3_busy_layout_and_typing`、`interrupted_permission_prompt_keeps_bar_working`。
- **AC-249-04、AC-207-07：** `no_suggestion_list_at_startup_or_after_empty_enter`。

## 測試結果（`daf3141f1`）

- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：2321 passed／0 failed／4 ignored。
- `module_lint.py`：OK 587，基準未調高。
- `SA-210.sh`：#12 FAIL（左右鍵移動游標，屬 SA-303，不在範圍），#10 SKIP，其餘 PASS。
- `SA-255.sh`：#4（無建議清單）PASS；1a、1b FAIL，已部署的 v0.10.0-rc.3 也同樣 FAIL。原因是腳本使用 `--permission-prompts auto`，棄用警告使啟動訊息多一行，與本 PR 無關。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #653 365d70e4fa6046403bce7defd18e6f7766ac494c（pr_merge.py）
