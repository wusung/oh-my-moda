**Task ID:** D-334
**PR:** #1046 https://github.com/wusung/oh-my-moda/pull/1046
**分支：** D-334-work-time
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/work-time-timestamp
**Head：** ca76f9f39800aa6990200c479185f8e03ad1840c
**標題：** work_time.py 支援 D-334 時間戳耗時算法（重推修正 PR #1046）
**開立：** task_pr.py 2026-12-31 07:30:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-334
**分支:** D-334-work-time
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/work-time-timestamp
**派工單:** handoff/D-334-swe-20262718.md

**純設定：** 是

`git log --oneline main..HEAD`:
ca76f9f39 D-334: 補寫 swe-20262718 修正筆記
70fcf12b0 flow: work_time.py 修正 claude ts_method 與 report 格式（修復 test_work_time 失敗）
fc56dfa01 flow: work_time.py 支援 D-334 時間戳耗時算法（coordinator 流程腳本）

改了哪些檔與原因：
- scripts/py/work_time.py：改用 ommd messages.jsonl 的 timestamp 欄位計算模型與工具耗時；epoch() 支援數字 timestamp 與 ISO 字串；自動偵測是否有 timestamp，有則用相鄰間隔算法，無則用舊算法；新增 ts_method 欄位；report() 表頭新增「算法」欄；claude_session 統一設 ts_method="legacy"（修復測試失敗）。
- scripts/tests/test_work_time.py：report() 新增「算法」欄後，將 `| nim/x |` 比對改用 `in` 而非 startswith。
- docs/notes/swe/D-334.md：補寫本輪（swe-20262718）修正筆記（退回項目、根因、教訓）。

驗收條件：
- bash -n / python3 -I -m py_compile 語法通過
- collect/report 執行正常，WORK-TIME OK
- scripts/tests/test_work_time.py 5 項測試通過（本機實測 OK）
- 舊紀錄（無 timestamp）仍用 legacy 算法；新紀錄（有 timestamp）用 timestamp 算法；結果分開標示
- goal 事件的 timestamp 是數字，另外處理（跳過間隔計算）

本次修正與原因：針對 PR #1046 merge-guard（crates/ 無改動，純設定未標）與 CI scripts-e2e 失敗，補上「純設定：是」標籤並修復 report 表頭變動導致的測試斷言失敗。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1046 4fb9e05124a1a776302f5798eec623a05de4ddda（pr_merge.py）
