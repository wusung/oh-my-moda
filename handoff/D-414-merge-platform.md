**Task ID:** D-414
**PR:** #1191 https://github.com/wusung/oh-my-moda/pull/1191
**分支：** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**Head：** e7c06ac672c3dbff60c0be00418f54d18898acda
**標題：** managed 設定損毀時中止啟動
**開立：** task_pr.py 2027-01-01 12:30:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-414
**分支:** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-swe-20262891.md

本次修正：PR #1191 合入 main 前擋下，退回原因 CI NEWFAIL 2 + merge-guard FAIL（見 handoff/D-414-verify-fail.md，run 53057586502 head 36bf97910d；head 885ed42b61 因改動 handoff/ 再次被 merge-guard 擋）。

1. CI NEWFAIL 2：d177_hook_layers::invalid_managed_switch_stops_startup、sa395_remote_tools::denied_calls_are_blocked_without_asking。根因：d177 舊斷言仍期待 managed 開關鍵非布林要結束碼 1；sa395 含「伺服器啟動後才寫 managed.json」的「managed deny」案例，期待連線時重讀，卻被啟動快照遮蔽。已在 076d09a88a 對齊至 D-414 managed 啟動契約（整檔非 JSON 物件才中止；單一欄位型別錯誤取最嚴格值並警告、啟動照常；managed 檔啟動讀一次快照，跨連線改檔需重新啟動才生效）。驗證：本機 cargo check -p oh-my-moda-cli --tests QUICK PASS；GitHub quick_test d177_hook_layers 12 項通過（run 53087842935）、sa395_remote_tools 11 項通過（run 53088139813）。
2. merge-guard FAIL：任務分支 commit 碰了 handoff/D-414-merge-platform.md。以 git checkout 7e75d0ce68e72bd94c8f6ea344fbe29b24b29291 -- handoff/D-414-merge-platform.md 還原至 merge-base，與筆記同一個 commit（e7c06ac672）；PR diff 不再觸及 handoff/（紀錄欄位僅由 task_pr.py 在本機重寫，不進 PR diff）。

git log --oneline main..HEAD（本輪含修正與筆記）：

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
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d177_hook_layers.rs：managed 開關欄非布林→啟動照常、結束碼 0、警告指名路徑與鍵名（不回顯值）、取最嚴格值（AC-167-07 PM 2027-01-01 修訂）
- oh-my-moda/crates/oh-my-moda-cli/tests/it/sa395_remote_tools.rs：移除連線後寫 managed.json 的「managed deny」案例；managed deny 應於伺服器啟動前寫入 managed.json（快照遮蔽）
- docs/notes/swe/D-414.md：補 2027-01-01 swe-20262891 節（結果／根因／教訓，引用 D-414-verify-fail.md）
- handoff/D-414-merge-platform.md：還原至 merge-base（merge-guard：任務分支不得改 handoff；重推時由 task_pr.py 更新 head／標題／開立）

驗收條件（D-414-merge-platform.md）：
- managed 檔讀不到、不是合法 JSON、頂層不是物件，或 deniedModels 的型別無法解讀 → 不啟動（結束碼 1）；--safe-mode、--bare 也一樣；錯誤只印路徑與鍵名或行列，不印檔案內容。
- --version、--help、update、install、doctor 仍可使用；doctor 會列出原因。
- 限制類的鍵型別錯誤時取最嚴格的值，照常啟動並警告。
- availableModels 為 []、null 或只含保留字時，只能使用管理者設定的預設模型。
- managed 檔在啟動時讀一次，修改後要重新啟動才生效。
- 使用者層與專案層設定檔損毀時的行為沒有改。
