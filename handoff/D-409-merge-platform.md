**Task ID:** D-409
**PR:** #1150 https://github.com/wusung/oh-my-moda/pull/1150
**分支：** D-409-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-409-swe-20262792
**Head：** a20954b026dd5270224347663d00e5fe20f5cd42
**標題：** D-409: 併入最新 main 並解決測試模組註冊衝突，重推 PR #1150
**開立：** task_pr.py 2027-01-02 15:59:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-409
**分支:** D-409-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-409-swe-20262792

本次修正：task PR #1150 與 main 衝突退回（/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-verify-fail.md：「退回原因：衝突」，分類實作缺陷）。在 worktree 內 `git merge main`（不 rebase／force）併入最新 main，解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 與 `docs/usage.md` 衝突，連同筆記 `docs/notes/swe/D-409.md`（新增 `## 2027-01-02 swe-20263099` 節）一併 commit（a20954b026）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-409-swe-20262792 log --oneline main..HEAD`：
a20954b026 D-409: 併入最新 main 並解決測試模組註冊衝突，重推 PR #1150
2e0c95a378 Merge branch 'main' into D-409-swe-20262792
bd7c296341 D-409: 併入 main 並解決測試模組註冊衝突，重推 PR #1150
5c5968c788 D-409: 併入 main 並解決測試模組註冊衝突，重推 PR #1150
1cd5de9085 D-409: 併入 main 並解決測試模組註冊衝突
d5f1744693 D-409: 併入 main 並解決 tests/it/main.rs 測試模組註冊衝突
3707aab734 D-409: 併入 main 並解決 tests/it/main.rs 測試模組註冊衝突
eb91a319bb D-409: 預設模型的封鎖判斷同時比對供應商後的名稱
05126f4463 D-409: deniedModels 繞過的重現測試

改了哪些檔與原因：
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：解決與 main 的測試模組註冊衝突，依字母序保留 `mod d378_plans_dir_scope;`、`mod d408_subagent_send;`、`mod d409_denied_models;`、`mod d420_session_start_long;` 四行並存，main 端 `// d382`～`// d419` 註解預留亦保留。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d409_denied_models.rs`：D-409 的重現與驗證測試（已於分支既有，合併後隨分支一併）。
- `docs/usage.md`：併入 main 後的衝突解決，同時保留 D-409 與 D-411 的 deniedModels 說明，僅記錄行為，不實作其他任務內容。
- `docs/notes/swe/D-409.md`：新增本輪筆記（結果、根因、教訓），與修正同一個 commit。
- 其餘為 `git merge main` 帶入 main 端內容（模組 d408/d411/d420/d444 等測試註冊與相關實作），PR 樹差異 main..HEAD 僅含 D-409 相關檔。

驗收條件（來自 D-409-merge-platform.md）：
- 預設模型的封鎖同時比對完整名稱與供應商後的名稱，包含別名展開後的結果。
- 開啟 `enforceAvailableModels` 時，改選的模型也會跳過被封鎖的條目。
- 未開啟 `enforceAvailableModels` 時，預設模型不在 `availableModels` 仍可啟動，維持不變。
- 名稱含 `/` 但不是已設定的自訂供應商，行為不變。
- 其他會送出被封鎖模型的路徑（`modelOverrides`、auto 模式分類器等）由 D-411 處理。

驗證：quick_test check oh-my-moda-cli QUICK PASS local (a20954b02)；quick_test test oh-my-moda-cli d409_ GitHub 執行中（背景 ID b8pw2zx5n，結果待產出）。
