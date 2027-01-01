**Task ID:** D-409
**PR:** #1150 https://github.com/wusung/oh-my-moda/pull/1150
**分支：** D-409-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-409-swe-20262792
**Head：** 2e0c95a3780b5c2c560088f2339cef1d2295bbb8
**標題：** deniedModels 只寫模型名稱時也封鎖自訂供應商的預設模型
**開立：** task_pr.py 2027-01-01 19:53:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-409
**分支:** D-409-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-409-swe-20262792

本次修正：task PR #1150 與 main 衝突退回（/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-verify-fail.md：「退回原因：衝突」，分類實作缺陷）。在 worktree 內 `git merge main`（不 rebase／force）併入最新 main，唯一衝突為 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`（HEAD 端 `mod d409_denied_models;` 與 main 端 `mod d408_subagent_send;` 競合同一位置），依字母序保留 `mod d378_plans_dir_scope;`、`mod d408_subagent_send;`、`mod d409_denied_models;`、`mod d420_session_start_long;` 四行並存，main 端 `// d382`～`// d419` 註解預留亦保留。連同筆記 `docs/notes/swe/D-409.md`（新增 `## 2027-01-01 swe-20262975` 節：結果、根因、教訓）一併 commit。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-409-swe-20262792 log --oneline main..HEAD`：
2e0c95a378 Merge branch 'main' into D-409-swe-20262792
bd7c296341 D-409: 併入 main 並解決測試模組註冊衝突，重推 PR #1150
5c5968c788 D-409: 併入 main 並解決測試模組註冊衝突，重推 PR #1150
1cd5de9085 D-409: 併入 main 並解決測試模組註冊衝突
d5f1744693 D-409: 併入 main 並解決測試模組註冊衝突
3707aab734 D-409: 併入 main 並解決 tests/it/main.rs 測試模組註冊衝突
eb91a319bb D-409: 預設模型的封鎖判斷同時比對供應商後的名稱
05126f4463 D-409: deniedModels 繞過的重現測試

改了哪些檔與原因：
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：解決與 main 的測試模組註冊衝突，保留 d378/d408/d409/d420 四行並存（字母序）。
- `docs/notes/swe/D-409.md`：新增本輪筆記（結果、根因、教訓），與修正同一個 commit。

驗收條件（來自 D-409-merge-platform.md）：
- 預設模型的封鎖同時比對完整名稱與供應商後的名稱，包含別名展開後的結果。
- 開啟 `enforceAvailableModels` 時，改選的模型也會跳過被封鎖的條目。
- 未開啟 `enforceAvailableModels` 時，預設模型不在 `availableModels` 仍可啟動，維持不變。
- 名稱含 `/` 但不是已設定的自訂供應商，行為不變。
- 其他會送出被封鎖模型的路徑（`modelOverrides`、auto 模式分類器等）由 D-411 處理。

驗證：quick_test check oh-my-moda-cli QUICK PASS local；quick_test test oh-my-moda-cli d409_ QUICK PASS（5 passed，run 53134438664）。
