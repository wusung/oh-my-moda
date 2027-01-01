**Task ID:** D-353
**PR:** #1187 https://github.com/wusung/oh-my-moda/pull/1187
**分支：** D-353-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792
**Head：** 15d37bf175714ee475e9558027dc69fa1389a471
**標題：** D-353：Stop hook 警告不再重複，--bare 套用所選代理（含 D-345）
**開立：** task_pr.py 2027-01-01 15:51:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-353（D-345 同併）
**分支:** D-353-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-353-swe-20262920.md

本次重推（同一張 PR #1187 更新，重新 review）：

- 以 `git merge main` 將 main 合入分支，解決 PR #1187 與 main 的合併衝突（head 81798a2cf8 → 15d37bf175），不 rebase、不 force。衝突點在 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：採 main 端註冊的 `sa384_plugin_mcp`、`sa384_plugin_mcp_policy` 兩 mod（保持字母序），與分支既有 `d345_bare_agent`、`d353_stop_warning_once` 並存；合併帶入 main 的 `docs/usage.md` 等同步入樹。
- 原任務內容不變：D-353 Stop hook 失敗警告的 stderr 只印一次（commit dc2298c94d）；D-345 `--bare` 搭配 `--agent` 時套用所選代理的系統提示（commit 78e92170c3），無 `--agent` 時行為不變。
- 2b 筆記：`docs/notes/swe/D-353.md` 增 `## 2027-01-01 swe-20262920` 節（結果、根因、教訓），與修正同一個 commit。

`git log --oneline main..HEAD`:

15d37bf175 D-353: 合入 main，解決 PR #1187 與 main 的合併衝突
81798a2cf8 Merge branch 'main' into D-353-swe-20262792
70be9a0926 D-353: 登記 tests/it 未註冊的 mod，清除 CI lint FAIL（d420_session_start_long、sa415_param_rules）
f8d45e0b0f Merge branch 'main' into D-353-swe-20262792
d8b7652305 D-353: 合入 main，解決 PR #1187 與 main 的合併衝突
b663d6ddb2 D-353: 記錄 PR #1187 與 main 合併衝突的修正筆記
34815ef724 Merge branch 'TESTLIST-anchors' into D-353-swe-20262792
6cfa5a0bb1 Merge branch 'main' into D-353-swe-20262792
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
78e92170c3 D-345: --bare 下套用 --agent 的系統提示
dc2298c94d D-353: Stop hook 警告的 stderr 只印一次

驗收條件：
- PR #1187 與 main 無合併衝突，GitHub 能合併（merge-guard 通過）。
- module_lint：MODULE-LINT OK（tests/it/ 所有測試檔皆已在 main.rs 註冊；未新增違規）。
- oh-my-moda-cli `d353_`：1 項通過（QUICK PASS run 53108748830）；`d345_`：2 項通過（QUICK PASS run 53109045228）。
- 僅修本任務問題；本次無「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」條件，故無未實作項目。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
