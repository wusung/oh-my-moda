**Task ID:** D-414
**PR:** #1191 https://github.com/wusung/oh-my-moda/pull/1191
**分支：** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**Head：** 885ed42b6163aef7a3fc1a01dfd0982c35906515
**標題：** managed 設定損毀時中止啟動
**開立：** task_pr.py 2027-01-01 11:07:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-414
**分支:** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-swe-20262874.md

本次修正：PR #1191 與 main 衝突（head 560690df10f494809c6380f2690cab4df7ed6043），GitHub 無法合併；退回原因「衝突」（D-414-verify-fail.md）。已在 worktree 執行 `git merge main`（不 rebase／force），衝突檔 handoff/D-414-merge-platform.md 與 oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs 皆已解決並 commit（885ed42b61）：

- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：d414_managed_abort 與 main 端 d420_session_start_long、sa415_param_rules 並行註冊，依字母序，不刪除 main 端模組
- handoff/D-414-merge-platform.md：保留本分支 PR 紀錄欄位（head／標題／開立），重推時由 task_pr.py 更新
- docs/notes/swe/D-414.md：補 2027-01-01 swe-20262874 節（結果／根因／教訓，引用 D-414-verify-fail.md）

`git log --oneline main..HEAD`（13 個提交，僅 D-414 相關）：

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

驗收條件（D-414-merge-platform.md）：

- managed 檔讀不到、不是合法 JSON、頂層不是物件，或 `deniedModels` 的型別無法解讀 → 不啟動（結束碼 1）；`--safe-mode`、`--bare` 也一樣；錯誤只印路徑與鍵名或行列，不印檔案內容。
- `--version`、`--help`、`update`、`install`、`doctor` 仍可使用；`doctor` 會列出原因。
- 限制類的鍵型別錯誤時取最嚴格的值，照常啟動並警告。
- `availableModels` 為 `[]`、`null` 或只含保留字時，只能使用管理者設定的預設模型。
- managed 檔在啟動時讀一次，修改後要重新啟動才生效。
- 使用者層與專案層設定檔損毀時的行為沒有改。

驗證結果：

- 本機 `quick_test.py check oh-my-moda-cli`：QUICK PASS local（cargo check -p oh-my-moda-cli --tests 通過，含本次合併改動）
- GitHub `d414_`：6 項通過（run 53079446209）
- GitHub `d179_`：11 項通過（run 53079764238）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
