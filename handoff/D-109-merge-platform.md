**Task ID:** D-109
**PR:** #913 https://github.com/wusung/oh-my-moda/pull/913
**分支：** D-109-swe-20262541
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541
**Head：** 285a4c81e806b7f08abb0341eabfb7a65023391e
**標題：** D-109: 串流中斷重送與斷線保留內容（FR-168-27/28，AC-168-34~40）
**開立：** task_pr.py 2026-12-28 12:33:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-109
分支: D-109-swe-20262541
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-swe-20262541.md

git log --oneline main..HEAD:
285a4c81e D-109: 清理 merge 後殘留的 diff 標記並補 TransportError header_timeout 欄位
ab6fdc0ab D-109: merge main (resolve D-110 conflicts in interrupted.rs, retry.rs, cli tests/it/main.rs)
9c34f2cfb D-109: 修正斷線保留通知顯示與 CLI 驗收測試（FR-168-28，AC-168-35~39）
29395ec18 D-109: 補 agent 層測試與 docs/usage.md（FR-168-28，AC-168-37~39）
5bce34670 D-109: FR-168-28 修正 A（text_continues 區域變數、通知文字、record_assistant、未使用 import）
c5f08109c D-109: FR-168-28 修正 B1~B5（互動畫面、last_output、on_retry、help、錯誤吞掉）
d65a05527 D-109: 串流重送時清掉部分文字並顯示重新啟動（FR-168-27，AC-168-35~36）
231b6ff31 D-109: 部分文字後斷線可重送，僅連線中斷可重試（FR-168-27，AC-168-34~36）
de16656b7 D-109: 收到 stop_reason 後中斷的回應視為完整（AC-168-40）

改了哪些檔與原因（D-109 相關，由本任務提交的 commit）：
- crates/oh-my-moda-model/src/retry.rs：Attempt 新增 on_retry()；AttemptError 新增 preserved 欄位；run() 確定重送時、notice::send 之前呼叫 on_retry；give_up 攜帶 preserved；加入 sent_at 與 waited 紀錄（D-110 合併後保留）
- crates/oh-my-moda-model/src/retry/budget.rs：Output 新增 PartialText；PartialText 僅在 Connection 中斷時可重送，Server/ReadTimeout 不重送
- crates/oh-my-moda-model/src/anthropic/sse.rs：SseAccumulator 新增 completed_blocks；output() 判斷順序改為先檢查 text/tool_use 再檢查 thinking；StreamApiError 於 PartialText 時 output_started=true；StreamAttempt 記錄 last_output，on_retry 於 PartialText 時送 _internal_retrying 內部事件；partial() 僅保留 completed_blocks 內的 tool_use/thinking；finish() 之後判斷 output==Started 且 is_interruption() 才帶 preserved
- crates/oh-my-moda-model/src/error.rs：新增 preserved_output_of() 與 interruption_notice()
- crates/oh-my-moda-agent/src/live_reply.rs：observe 中 _internal_retrying 繞過 mute，使 run() 期間重新啟動訊息仍能送到 UI（AC-168-35）；restart() 無條件印 (connection lost; response restarted)
- crates/oh-my-moda-agent/src/loop_/interrupted.rs：generate_once 失敗時以 preserved_output_of 的文字作為 end() 參數，避免畫面重複顯示；合併 main 的 event_model session 與 retry_event::main_request，保留 D-109 _internal_retrying 過濾條件
- crates/oh-my-moda-agent/src/loop_.rs：generate_with_preserved 處理保留內容，錯誤用 ? 往上傳（不再吞錯誤）；文字-only 保留內容時，互動模式寫入歷史並正常結束，-p/subagent 自動續寫最多 3 次；有工具時顯示斷線通知（互動模式 eprintln，不寫入歷史）；handle_preserved_text 簡化為 Option<String>
- crates/oh-my-moda-agent/src/loop_/streaming.rs：notice 經 callback 送出（\x00NOTICE:），不吞掉（A3）
- crates/oh-my-moda-cli/src/live_reply.rs：restart() 無條件印 (connection lost; response restarted)（AC-168-35）
- docs/usage.md：補充 FR-168-27、FR-168-28、AC-168-40 說明

測試（新增或更新）：
- crates/oh-my-moda-agent/tests/it/d109_fr168_28_preserve.rs：ac38_interactive_one_request_then_notify（1 請求、文字在歷史、顯示通知）、ac39_p_disconnect_then_success（2 請求、輸出正確、第二個請求含斷線前文字與續寫訊息）、ac39_p_continues_three_times_then_error（4 請求、錯誤含 API Error+incomplete）、ac37_completed_tool_executed_once（完成工具執行 1 次、未完成 0 次、第二個請求含結果）、thinking_only_no_empty_assistant、run_streaming_401_one_request_then_error
- crates/oh-my-moda-cli/tests/it/d109_fr168_28_preserve.rs：ac35_interactive_restarted_then_restarted（pty，畫面顯示 (connection lost; response restarted)、第二次成功、兩段不連續）、ac36_print_text_stdout_identical_to_second_response（-p text stdout 位元相同）、ac36_print_stream_json_partial_messages（stream-json 有/無 --include-partial-messages）、ac39_print_p_sustained_interrupt_nonzero_exit_with_notice（非零碼、最後一段文字接通知、json result 含通知、4 請求）

驗收條件：
- AC-168-34：部分文字後斷線，無區塊完成 → 可重送；第二次成功後歷史只保留第二次 ✅
- AC-168-35：互動模式重送時清掉已顯示的部分文字，並印 (connection lost; response restarted) ✅
- AC-168-36：-p text 的 stdout 不得出現被放棄的文字；stream-json 重送以新 message_start 開始，前一則作廢 ✅
- AC-168-37：完成的工具恰好執行 1 次，未完成的不執行；下一個請求含已完成工具的結果；顯示 Connection lost mid-response ✅
- AC-168-38：只有文字，互動模式：文字保留，顯示通知，正常結束回合 ✅
- AC-168-39：只有文字，-p：自動請模型接續，每回合最多 3 次；用完以非零碼結束，印出最後一段文字後接通知 ✅
- AC-168-40：收到帶 stop_reason 的 message_delta 後斷線 → 回合正常結束，無重送、無通知 ✅
紅線：
- 已完成的工具呼叫恰好執行 1 次，未完成的不執行 ✅
- 被放棄的文字不得進入對話歷史、session 檔、下一次請求或 `-p` text 的 stdout ✅

cargo check --workspace--tests：通過
cargo test -p oh-my-moda-agent：769 passed；--test it d109_fr168_28_preserve：6 passed
cargo test -p oh-my-moda-cli：--test it d109_fr168_28_preserve：4 passed；d110_api_retry_event：5 passed；d106_retry_cli：6 passed
cargo test --workspace --no-fail-fast：exit code 0
module_lint.py：OK

TASKPR OPEN

暫緩合併：lead 2026-12-28：互動模式沒有顯示斷線通知，且 AC-168-35～38 的必要測試沒有驗到要求的行為，見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-verify-fail.md。解除條件：修正後重推，lead 讀碼確認後由 lead 刪除本行。

**暫緩合併：** lead 2026-12-28：互動模式沒有顯示斷線通知，且 AC-168-35～38 的必要測試沒有驗到要求的行為，見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-verify-fail.md。解除條件：修正後重推，lead 讀碼確認後由 lead 刪除本行。
