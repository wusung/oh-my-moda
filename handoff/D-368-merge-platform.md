**Task ID:** D-368
**PR:** #1195 https://github.com/wusung/oh-my-moda/pull/1195
**分支：** D-368-swe-20262819
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-368-swe-20262819
**Head：** cba57f43a365c94ecc7162e6eafd98d8a53af781
**標題：** D-368: 內部 git/gh 不帶自訂標頭（REQ-303 FR-303-D368-1～2）
**開立：** task_pr.py 2027-01-01 19:53:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-368（PR 檢查沒過，修正）。REQ-303 FR-303-D368-1～2（PM 2026-12-31 採用）：自訂標頭在 Bash、hook、stdio MCP 保留（照 CC），ommd 內部 git/gh 不帶；金鑰維持移除。

分支：D-368-swe-20262819
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-368-swe-20262819
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-368-swe-20262974.md（本輪）
原失敗檔：/home/ubuntu/Workspace/oh-my-moda/handoff/D-368-verify-fail.md（CI FAIL run 53061295058 lint job=lint；run 53054136186 it 編譯失敗 E0433，已由 01bab2d4a9 修正）
PR 紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/D-368-merge-platform.md（PR #1195）

git log main..HEAD：
cba57f43a3 D-368: 合併 main 解決 PR #1195 與 main 的合併衝突；補 2027-01-01 swe-20262974 筆記
ea93aa83eb D-368: callsites.json 隨 internal_git_command 遷移下修 spawn 清單（CI lint callsite_lint FAIL）
01bab2d4a9 D-368: 修正 it 測試目標編譯失敗（d368_git_env.rs 未匯入 std::fs::Permissions，E0433）
22ea9340ec D-368: 內部 git/gh 不帶自訂標頭（REQ-303 FR-303-D368-1～2）

本次修正與原因：
- `git merge main` 解決 PR #1195 與 main 的合併衝突（base 90b31cd57d，main 超前 342 commit）：唯一衝突檔 crates/oh-my-moda-agent/tests/it/main.rs，同時保留 d368_git_env 與 d408_send_message 並依字母序排列。
- docs/notes/swe/D-368.md：追加 `## 2027-01-01 swe-20262974` 節，記錄本輪退回結果、根因與教訓。

驗收條件：
- callsite_lint.py：CALLSITE-LINT OK（本機已通過）
- module_lint：MODULE-LINT OK，baseline 未調高（本機已通過）
- cargo test d368：oh-my-moda-agent it 2 passed、oh-my-moda-config --lib 4 passed（GitHub quick_test 已通過）
- CI lint job=lint 重跑預期 PASS；cargo test 與完整 lint 由 CI 全套判定

PR 保持開著，重推後同一張 PR 更新、重新 review；不合併、不移除 worktree、不直接執行 gh、不 prompt platform。

**已合入：** PR #1195 edf68dfc5dbaf68699bd4ff205d04dc0c2a2d863（pr_merge.py）
