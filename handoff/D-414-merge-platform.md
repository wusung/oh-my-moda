**Task ID:** D-414
**PR:** #1191 https://github.com/wusung/oh-my-moda/pull/1191
**分支：** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**Head：** 28051cba4b301442c02bfc18ae15f019be5e50ed
**標題：** [D-414-swe-20262788] managed 設定損毀時中止啟動
**開立：** task_pr.py 2027-01-01 13:37:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-414
**分支:** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-swe-20262904.md

本次重推（swe-20262904）：PR #1191 先前因「與 main 衝突」、「CI NEWFAIL 2（d177_hook_layers、sa395_remote_tools，run 53057586502）」、「merge-guard FAIL（任務分支 commit 改動 handoff/）」退回；上一輪已在本地全部修正（7b706b3135 合併 main 解衝突，076d09a88a 對齊 d177/sa395 與 managed 啟動契約，e7c06ac672 還原 handoff/ 至 merge-base，03f20b8a01 修正 version_gate.rs 多餘大括號），d177 12 項、sa395 11 項於 GitHub QUICK PASS。本輪無程式碼行為變更，僅補交接筆記（28051cba4b，見 docs/notes/swe/D-414.md 2027-01-01 swe-20262904 節），並重新驗證：quick_test check oh-my-moda-cli 本機 QUICK PASS；d177 12 項 QUICK PASS（run 53094864551）；sa395 11 項 QUICK PASS（run 53095154497）。

`git log --oneline main..HEAD`（本輪含修正與筆記）：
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
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
777ff89b2c D-414: 修正單元測試參數順序，d174、sa359 改斷言中止啟動
20f7c987fc D-414: managed 讀取端改讀啟動時的快照
2b016bd067 D-414: managed 設定損毀時中止啟動，doctor 列出原因
595e636f83 D-414: 端對端測試（修正前應失敗）
306fac33a3 D-414: managed 設定的檢查與改寫模組，空的允許清單只剩管理者預設模型

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/setup/version_gate.rs：衝突解決（pub(super) 可見性、Doctor { ..}）；移除多餘結束大括號
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：sa369_catalog 與 main 端新模組並存，依字母序註冊；新增 d414_managed_abort，d177/sa395 對照 D-414 managed 啟動契約
- oh-my-moda/docs/notes/swe/D-414.md：追加 2027-01-01 swe-20262904 節（結果／根因／教訓）
- handoff/D-414-merge-platform.md：已還原至 merge-base，PR diff 不再觸及 handoff/

驗收條件（D-414-merge-platform.md）：
- managed 檔讀不到、不是合法 JSON、頂層不是物件，或 deniedModels 的型別無法解讀 → 不啟動（結束碼 1）；--safe-mode、--bare 也一樣；錯誤只印路徑與鍵名或行列，不印檔案內容。
- --version、--help、update、install、doctor 仍可使用；doctor 會列出原因。
- 限制類的鍵型別錯誤時取最嚴格的值，照常啟動並警告。
- availableModels 為 []、null 或只含保留字時，只能使用管理者設定的預設模型。
- managed 檔在啟動時讀一次，修改後要重新啟動才生效。
- 使用者層與專案層設定檔損毀時的行為沒有改。
