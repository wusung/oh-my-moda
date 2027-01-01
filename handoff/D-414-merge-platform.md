**Task ID:** D-414
**PR:** #1191 https://github.com/wusung/oh-my-moda/pull/1191
**分支：** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**Head：** 2377dcc6301180a19ef16a1627b06471e7e073b5
**標題：** [D-414-swe-20262788] managed 設定損毀時中止啟動
**開立：** task_pr.py 2027-01-01 18:00:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-414
**分支:** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-swe-20262946.md

本次重推（swe-20262946）：PR #1191 先前因「與 main 衝突」、「CI NEWFAIL 2（d177_hook_layers、sa395_remote_tools，run 53057586502）」、「merge-guard FAIL（任務分支 commit 改動 handoff/）」退回；本輪在 worktree 執行 `git merge main`（不 rebase／force）解決與 main 的衝突（3 處衝突區塊：handoff/D-414-merge-platform.md、tests/it/d179_broken_settings_mcp.rs、tests/it/main.rs），並 `git checkout main -- handoff/D-414-merge-platform.md` 還原交接單，使 PR diff 不碰 handoff/。僅衝突解決與筆記，無程式碼行為變更。

驗證：quick_test check oh-my-moda-cli QUICK PASS（local 2377dcc63）；d177_hook_layers 12 項 QUICK PASS（run 53122106782）；sa395_remote_tools 23 項 QUICK PASS（run 53122466550）。

`git log --oneline main..HEAD`（本輪含修正與筆記）：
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

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/setup/version_gate.rs：D-414 managed 啟動閘（之前合併 main 時解決的衝突）
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：d414_managed_abort 與 main 端 d420_session_start_long、sa415_param_rules 並存，依字母序註冊
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d179_broken_settings_mcp.rs：managed.json 損毀一律 assert_aborted（結束碼 1，不啟動任何伺服器）
- oh-my-moda/docs/notes/swe/D-414.md：追加 2027-01-01 swe-20262946 節（結果／根因／教訓）
- handoff/D-414-merge-platform.md：還原至 main 版本，PR diff 不再觸及 handoff/

驗收條件（D-414-merge-platform.md）：
- managed 檔讀不到、不是合法 JSON、頂層不是物件，或 deniedModels 的型別無法解讀 → 不啟動（結束碼 1）；--safe-mode、--bare 也一樣；錯誤只印路徑與鍵名或行列，不印檔案內容。
- --version、--help、update、install、doctor 仍可使用；doctor 會列出原因。
- 限制類的鍵型別錯誤時取最嚴格的值，照常啟動並警告。
- availableModels 為 []、null 或只含保留字時，只能使用管理者設定的預設模型。
- managed 檔在啟動時讀一次，修改後要重新啟動才生效。
- 使用者層與專案層設定檔損毀時的行為沒有改。
