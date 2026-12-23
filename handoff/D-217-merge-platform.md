**Task ID:** D-217
**PR:** #731 https://github.com/wusung/oh-my-moda/pull/731
**分支：** D-217-swe-20262335
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-217-swe-20262335
**Head：** 23dccd96b3174c5536f978865ad19f8e93642863
**標題：** D-217: 中斷後保留完整歷史，核准詢問支援 Esc（含 D-218）
**開立：** task_pr.py 2026-12-23 23:06:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-217（含 D-218）
**分支：** D-217-swe-20262335
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-217-swe-20262335
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-217-swe-20262335.md

## Commit
- `b9e106106` D-217: 中斷回合後保留完整歷史，並補上缺少的工具結果
- `853d051a2` D-218: 核准詢問中按 Esc 中斷回合
- `97bd10b51` 合併 main
- `3ba12e82c` D-217: 筆記

## 問題
- 中斷會直接丟棄回合的 future，已收到的文字與工具狀態一併消失，歷史留下沒有結果的 `tool_use`。
- 核准詢問以整行模式讀取，按 Esc 沒有作用。

## 改動
- `agent/src/history/live_turn.rs`、`loop_/interrupted.rs`：進行中的狀態放在 `HistoryRecorder`。中斷後保留已收到的文字與完成的結果，其餘呼叫補上「沒有執行」或「執行中被中斷」，並加一則中斷說明。
- `agent/src/history/repair.rs`：恢復舊會話時，在記憶體補上缺少的結果，不改寫檔案。
- `cli/src/turn_interrupt.rs`：Esc、Ctrl+C、`ommd stop`、逾時、SIGTERM 走同一個收尾，在 `Interrupt` hook 之前完成。
- `ui/src/stdin_gate/esc_key.rs`、`prompt.rs`：詢問期間 Esc 立即生效，結束後還原終端設定。
- `agent/src/loop_helpers.rs`、`loop_/prompt_answer.rs`、`loop_/file_gate.rs`：按 Esc 後不回傳答案，等到回合中斷，避免跳出下一個詢問或送出請求。
- `docs/usage.md`：更新中斷與核准詢問的說明（v0.11.0 起，尚未出版）。

## 測試（合併 main `178d86259` 之後）
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：3661 passed、0 failed、8 ignored
- `module_lint.py`：`MODULE-LINT OK 866`
- 測試期間 main 又合入 #722（D-213）；`git merge-tree` 無衝突，合併後的組合未在本機測試。

## 驗收條件
- D-217：下一個請求中每個 `tool_use` 都有結果；Esc／Ctrl+C、串流／非串流、Anthropic／OpenAI 相容格式；`--resume` 與舊會話；中斷 10 次仍可對話。
- D-218：AC-316-01～08 逐項有 PTY 測試；在第一個詢問按 Esc 連跑 50 次，沒有第二個詢問、命令執行或新請求。
- 測試與驗收的逐項對應見交接單 Reply。

## 未測
- #715（D-198）尚未合入，中斷後立即送出排隊訊息的順序未測。
- 真實端點是否拒絕缺少 `tool_result` 的請求：本機 ommd 沒有可用的金鑰，無法確認。

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**暫緩合併：** head 23dccd96b 與最新 main（含 #737）合在一起時，d217_queued_messages 3 項失敗（測試仍比對舊的排隊前綴）；解除條件：swe-20262355 併入 main、修正並重推，由 lead 移除本行
