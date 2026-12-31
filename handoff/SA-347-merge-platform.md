**Task ID:** SA-347
**PR:** #1059 https://github.com/wusung/oh-my-moda/pull/1059
**分支：** SA-347-swe-20262723
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262723
**Head：** ffdb766fbe54b88e262c5f033fc75376b759cee0
**標題：** 子代理自有對話紀錄與自動壓縮（REQ-310 批次 5b 第 1 個 commit）
**開立：** task_pr.py 2026-12-31 09:10:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-347（REQ-310 批次 5b：子代理自動壓縮，修正 PR #1059 檢查沒過的 3 項測試失敗）
分支: SA-347-swe-20262723
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262723/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-swe-20262725.md

本次修正：依 lead 裁決，產品碼（83c4396fa）不動，只改測試 crates/oh-my-moda-cli/tests/it/sa347_subagent_compact.rs，並補交接單筆記 docs/notes/swe/SA-347.md（新節 2026-12-31 swe-20262725）。

失敗原因（原始：run 52873894640 sa347_subagent_compact::{t3_,t4_,t5_}）：
- t3 超限後重送：腳本沒有讀檔，子代理第一次請求就超限時沒有內容可壓縮；改為先 read_call 再 400→摘要→重送。
- t4 DISABLE_AUTO_COMPACT：移除多餘的 read_call，保持 3 請求、無摘要請求，requests[2] 含 "Prompt is too long" 且不含 "/clear"。
- t5 摘要失敗：刪除多餘 text("SUB-DONE")，請求數 4、main request 含 "automatic compaction failed"。
同時新增 last_message() 輔助與 t1/t4/t5 新斷言；t6 stream-json 對照組改用 script_main_compacts()，刪除 script_stream_json。

git log --oneline main..HEAD:
ffdb766fb SA-347: fix subagent self-compact integration test assertions (swe-20262725)
bd50e722e SA-347: 修正子代理自動壓縮整合測試（lead 審查）
22be14af6 SA-347: 修正 auto_compact 單元測試計數（AtomicUsize 取代 usize）
83c4396fa SA-347: 子代理自有對話紀錄（批次 5b 第 1 個 commit）

驗收條件（不變，REQ-310 FR-310-30 / AC-310-23）：
- 子代理用量達門檻時只壓縮自己的對話，主對話請求不變。
- oh-my-moda-cli sa347_：QUICK PASS 78 passed / 0 failed（run 52875976735）。
- module_lint OK。
- 第 2 個 commit（子代理紀錄檔與清理）未進行，依導交單 step 4 在 TASKPR OPEN 後結束，等 lead 審查再重推。

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1059 7f073e71ebf49a44a9cf121ffcf023906ab92fe5（pr_merge.py）
