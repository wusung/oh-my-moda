**Task ID:** D-414
**PR:** #1191 https://github.com/wusung/oh-my-moda/pull/1191
**分支：** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**Head：** 36bf97910d535238ea4f23dab2c194a8df811474
**標題：** managed 設定損毀時中止啟動，與 main 衝突已解決
**開立：** task_pr.py 2027-01-01 07:47:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-414
**分支:** D-414-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-swe-20262828.md

本次修正：PR #1191 與 main 衝突（head 560690df10f494809c6380f2690cab4df7ed6043），GitHub 無法合併；退回原因「衝突」（D-414-verify-fail.md）。已在 worktree 執行 `git merge main`（不 rebase／force），唯一衝突檔 `oh-my-moda/crates/oh-my-moda-cli/tests/it/d179_broken_settings_mcp.rs` 全部 9 處衝突區塊已解決：

- managed.json 損毀（讀不到、非合法 JSON、頂層非物件、`[]`、權限 000、目錄、斷連結）：取 `assert_aborted`，結束碼 1，中止啟動，不啟動任何伺服器，錯誤只印路徑與鍵名或行列（不印檔案內容）；`--safe-mode`、`--bare`、`--interactive`、`doctor` 一樣中止／列出原因。
- 使用者層／專案層設定檔損毀：保留 `assert_blocked`（行為不變，仍阻斷 MCP 但不中止啟動）。
- `ac15_one_warning_lists_every_file_and_stdout_stays_json`：改用 3 參數 `session` 簽章，正確列出 `home/.ommd/settings.json` 與 `proj/.claude/settings.json` 兩個損毀檔。

同一個 commit 另加筆記 `docs/notes/swe/D-414.md` 尾節（根因：main 前進後同一檔與分支並行修改；教訓：re-take 前先 `git merge main` 並把每個衝突區塊看完，managed.json 損毀一律取 `assert_aborted`，不要把 main 端舊斷言誤帶回）。

`git log --oneline main..HEAD`：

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

- 本機 `cargo check -p oh-my-moda-cli --tests`：QUICK PASS local 36bf97910
- `d414_`：6 項通過（GitHub run 53056942004）
- `d179_`：11 項通過（GitHub run 53057201875）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
