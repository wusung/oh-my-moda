**Task ID:** D-414
**PR:** #1191 https://github.com/wusung/oh-my-moda/pull/1191
**分支：** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**Head：** bd5af978e504f0c7804b48cff17687173cabf9d2
**標題：** [D-414-swe-20262788] managed 設定損毀時中止啟動
**開立：** task_pr.py 2027-01-01 19:42:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-414
**分支:** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-swe-20262973.md

本次重推（swe-20262973）：PR #1191 前輪 CI FAIL（run 53122763082，head 2377dcc630）CI NEWFAIL 2
d179_broken_settings_mcp::ac14_project_flag_and_plugin_servers、
sa384_plugin_mcp_policy::restricted_modes_do_not_start_plugin_servers；merge-guard 無新失敗（2377dcc630 已還原 handoff/，不碰 handoff/）。
修正：
- d179 ac14 插件區塊合併解衝突時漏寫 `s.put("managed.json", TRUNCATED)`，managed 維持合法內容不中止，assert_aborted 期待結束碼 1 失敗；補回寫入後再 assert_aborted。
- sa384 T8 損毀案例仍期待損毀 managed 以 exit 0 繼續啟動，與 D-414「整檔非 JSON 物件中止，結束碼 1」驗收條件衝突；改為期待結束碼 1、不建立對話（requests 為空）、外掛伺服器不啟動、stderr 含「未啟動：managed 設定」（參照 076d09a88a 對齊 d177/sa395 的做法）。
- docs/notes/swe/D-414.md 補 2027-01-01 swe-20262973 節（結果／根因／教訓）。

本次修正與原因（git log --oneline main..HEAD）：
bd5af978e5 D-414: 對齊 d179/sa384 測試至 D-414 managed 啟動契約
2377dcc630 D-414: 合併 main 解決 PR #1191 與 main 的衝突，還原 handoff/，補 swe-20262946 筆記
28051cba4b D-414: 補 2027-01-01 swe-20262904 筆記，準備重推 PR #1191
03f20b8a01 D-414: 修正 version_gate.rs 多餘的結束大括號
7b706b3135 D-414: 合併 main，解決 PR #1191 與 main 的衝突
e7c06ac672 D-414: 還原 handoff/ 至 merge-base，補 swe-20262891 筆記
885ed42b61 D-414: 合併 main，解決 PR #1191 與 main 的衝突
dcc00ca060 D-414: 同步 PR 記錄 Head 至重推後的分支頂端
076d09a88a D-414: 對齊 d177 與 sa395 測試至 D-414 managed 啟動契約
36bf97910d D-414: 合併 main，解決 d179 設定檔損毀測試衝突
560690df10 Merge branch 'TESTLIST-anchors' into D-414-swe-20262788
59a8c4332b Merge branch 'main' into D-414-swe-20262788
0a6b171b7e D-414: 測試替身的模型清單包含測試用模型，並核對中止原因
777ff89b2c D-414: 修正單元測試參數順序，d174、sa359 改斷言中止啟動
20f7c987fc D-414: managed 讀取端改讀啟動時的快照
2b016bd067 D-414: managed 設定損毀時中止啟動，doctor 列出原因
595e636f83 D-414: 端對端測試（修正前應失敗）
306fac33a3 D-414: managed 設定的檢查與改寫模組，空的允許清單只剩管理者預設模型

驗收條件（D-414-merge-platform.md）：
- managed 檔讀不到、不是合法 JSON、頂層不是物件，或 deniedModels 的型別無法解讀 → 不啟動（結束碼 1）；--safe-mode、--bare 也一樣；錯誤只印路徑與鍵名或行列，不印檔案內容。
- --version、--help、update、install、doctor 仍可使用；doctor 會列出原因。
- 限制類的鍵型別錯誤時取最嚴格的值，照常啟動並警告。
- availableModels 為 []、null 或只含保留字時，只能使用管理者設定的預設模型。
- managed 檔在啟動時讀一次，修改後要重新啟動才生效。
- 使用者層與專案層設定檔損毀時的行為沒有改。

驗證：quick_test check oh-my-moda-cli QUICK PASS（local bd5af978e）；d179_broken_settings_mcp GitHub QUICK PASS；sa384_plugin_mcp_policy::restricted_modes_do_not_start_plugin_servers GitHub QUICK PASS。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
