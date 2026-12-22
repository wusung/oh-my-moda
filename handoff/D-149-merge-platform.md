**Task ID:** D-149
**PR:** #639 https://github.com/wusung/oh-my-moda/pull/639
**分支：** D-149-swe-20262243
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-149-swe-20262243
**Head：** 0c0f32dd2026eae3dd7076ec4a6b69e7ec4f0bc3
**標題：** D-149: 核准詢問只採用詢問出現後的輸入
**開立：** task_pr.py 2026-12-23 01:17:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
核准詢問原本會採用詢問顯示之前輸入的內容：回合進行中先打的 `y`，會讓使用者還沒看到的命令直接執行。啟動時的專案 MCP 伺服器核准也有同樣問題。

現在只有詢問顯示之後的輸入才算答案。#598 已合入，本分支已併入 main。

## 行為變更

- 詢問顯示前輸入的內容（含還沒按 Enter 的字）不再回答詢問。整行在回合結束後成為下一則訊息，未完成的字留在輸入列。
- 一次多打的答案只有第一行有效，其餘不會回答下一個或重新出現的詢問。
- 詢問顯示前按的 Esc 會中斷回合，不顯示詢問。
- 適用於工具權限、auto mode 分類器、進入或移除 worktree、plan mode 選單，以及啟動時的專案 MCP 核准。
- stdin 不是終端時行為不變。

## 做法

`stdin_gate::ask_line` 與 `select_menu::select` 由呼叫端傳入印出詢問的動作，順序固定為：宣告等待、取得 stdin 鎖、把既有輸入移到保留區、印出詢問、讀答案。既有輸入包含暫存區、標準輸入的內部緩衝與終端尚未讀取的內容；最後一項要暫時關閉整行模式才讀得到。公開的 `read_line` 已移除。

## 修改的既有測試

- `ac200_07_user_mode_keeps_y_n_prompt`：原本一開始就送出 `y`，改為詢問出現後才送，斷言不變。
- `pending_and_prompt_flag`：移除「暫存區的整行可當答案」的斷言，改測保留區順序。
- `race_tests::child`：改呼叫 `ask_line`，斷言不變。

## 測試

- `cargo test --workspace --no-fail-fast`：2195 passed、0 failed、4 ignored。
- 新增 `d149_prompt_typeahead.rs`（PTY 端到端 8 項，兩種畫面模式各跑一次），修正前全部失敗。
- 詢問出現後立刻回答，連續 100 次都採用且不殘留；另有監看器同時搶讀的版本。
- `d128_classifier_unclear_reply_is_refused_in_interactive_mode` 連續 30 次，0 次失敗。

## 未涵蓋

`purge`、`import`、`auth login`、`auto-mode reset`、`ultrareview` 等獨立子命令的確認仍直接讀 stdin，不在本單範圍。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #639 197280b15ec044c5c610433c4ad7db91d74bd449（pr_merge.py）
