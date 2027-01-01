**Task ID:** D-368
**PR:** #1195 https://github.com/wusung/oh-my-moda/pull/1195
**分支：** D-368-swe-20262819
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-368-swe-20262819
**Head：** 01bab2d4a90dcb2c28f4134f8f626b984923a1dd
**標題：** D-368: 內部 git/gh 不帶自訂標頭（REQ-303 FR-303-D368-1～2）
**開立：** task_pr.py 2027-01-01 08:19:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-368（PR 檢查沒過，修正）。REQ-303 FR-303-D368-1～2（PM 2026-12-31 採用）：自訂標頭在 Bash、hook、stdio MCP 保留（照 CC），ommd 內部 git/gh 不帶；金鑰維持移除。

分支：D-368-swe-20262819
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-368-swe-20262819
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-368-swe-20262834.md
原失敗檔：/home/ubuntu/Workspace/oh-my-moda/handoff/D-368-verify-fail.md（CI FAIL run 53054136186，cargo test 建置失敗但 log 無失敗測試，分類：實作缺陷）
PR 紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/D-368-merge-platform.md（PR #1195）

git log main..HEAD：
01bab2d4a9 D-368: 修正 it 測試目標編譯失敗（d368_git_env.rs 未匯入 std::fs::Permissions，E0433）
22ea9340ec D-368: 內部 git/gh 不帶自訂標頭（REQ-303 FR-303-D368-1～2）

本次修正與原因：
- crates/oh-my-moda-agent/tests/it/d368_git_env.rs：補匯入 `std::fs::{self, Permissions}`。D-368 新測試使用 `Permissions::from_mode`，但只匯入 `std::os::unix::fs::PermissionsExt`，缺 `std::fs::Permissions` 導致 `error[E0433]: cannot find type 'Permissions' in this scope`，oh-my-moda-agent `it` 測試目標無法編譯，CI `cargo test` 整體失敗。此為 D-368 自身新測試的實作缺陷。
- docs/notes/swe/D-368.md：追加 `## 2027-01-01 swe-20262834` 節，記錄 CI 失敗結果、根因與教訓（引用 D-368-verify-fail.md 原文）。

驗收條件：
- cargo test -p oh-my-moda-config d368：4 passed（本機已通過）
- quick_test.py test oh-my-moda-agent d368：QUICK PASS run 53060991414，test result: ok. 2 passed; 0 failed
- module_lint：MODULE-LINT OK，baseline 未調高（本機已通過）

PR 保持開著，重推後同一張 PR 更新、重新 review；不合併、不移除 worktree、不直接執行 gh、不 prompt platform。
