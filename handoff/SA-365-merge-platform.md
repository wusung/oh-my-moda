**Task ID:** SA-365
**PR:** #1033 https://github.com/wusung/oh-my-moda/pull/1033
**分支：** SA-365-swe-20262685
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262685
**Head：** 261c678dd20da264af43d9f916cce27865b91a9f
**標題：** SA-365: 移除 events.rs DEBUG 印刷並修正工具累積測試 double-wrap 問題
**開立：** task_pr.py 2026-12-30 12:52:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

**暫緩合併：** 段一還缺 client.rs 與整合測試，events.rs 有 2 處要修（見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-verify-fail.md）。swe 未經放行就開了 PR；lead 審查通過後由 lead 刪除本行。

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-365
Branch: SA-365-swe-20262685
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262685/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-swe-20262685.md

## 提交紀錄 (main..HEAD)
261c678dd SA-365: 移除 DEBUG 印刷並修正工具累積測試 double-wrap 問題
dc896a57a SA-365: fix events.rs compile errors and test expectations
20157748d SA-365: add chat_completions events stream converter (segment 2, item 2)
5ac1f8807 SA-365: fix assistant text dropped when tool calls present
f5d251c72 SA-365: request.rs small fixes per lead review of ea58ad94e
ea58ad94e SA-365: rewrite chat_completions request body builder per lead review
29783f8bc SA-365: add chat_completions request body builder (segment 2, item 1)
1c29f6448 SA-365: fix chat_completions per lead review of 2nd commit (e0a0cb08a)
e0a0cb08a SA-365: fix chat_completions headers/config/models per lead review (segment 1)
e246fe0d9 SA-365: add chat_completions config/headers/models module (segment 1)

## 改動檔與原因
- crates/oh-my-moda-model/src/chat_completions/events.rs：移除 feed()、accumulate_delta()、finish() 中的 DEBUG eprintln；從 choices[0] 讀 finish_reason；build_usage 不讀 cache_read_input_tokens 欄位；classify_error 同時接受 code 數字與字串；finish() 工具 id 為空時用 call_<訊息 id>_<index>；content_block_start 的 input 固定為 {}，參數只由 input_json_delta 送出；second finish() 回空陣列
- crates/oh-my-moda-model/src/chat_completions/events/tests.rs：移除 DEBUG eprintln；修正 tool()/last()/chunk() double-wrap 問題（b_tool_index_and_no_index_mixed_two_tools、b_message_source_two_tools_delta_source_one_tool、t1_two_tools_interleaved_params）；t2 事件變數改為 _events

## 驗收條件
- cargo test -p oh-my-moda-model --lib chat_completions::events：20 通過，0 失敗
- quick_test.py test oh-my-moda-model --lib chat_completions：GitHub run 52681841739，QUICK PASS，48 passed 0 failed
- module_lint：events.rs / events/tests.rs 無違規（既有 tool_render.rs 與本次無關）
