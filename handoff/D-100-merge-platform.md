**Task ID:** D-100
**PR:** #582 https://github.com/wusung/oh-my-moda/pull/582
**分支：** D-100-swe-20262158
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262158
**Head：** 2a3aa2e0cbf3c8ac7c852fc20c00440fc5bf7b85
**標題：** D-100: 驗證 managed settings 一般純量在 file 層存在時生效
**開立：** task_pr.py 2026-12-22 01:45:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-100
分支：D-100-swe-20262158
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262158
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-100-swe-20262158.md

本次修正與原因：
本 worktree 已從含 D-100 修正的 main 開出（HEAD c4a4ffd26，merge-base main b567aa523），無需額外程式碼變更。已在 worktree 內驗證：
- cargo check --workspace --tests：通過（exit 0，僅預先存在 dead-code 警告）
- cargo test --workspace --no-fail-fast：oh-my-moda-config 371 測試全通過；其餘失敗為預先存在的 auth 來源解析測試（3 個 auth::tests + 3 個 auth_status 整合測試），與 managed settings merge 邏輯無關，與 PR #542 已合入 main 的 CI 結果一致（7 個 sa043 失敗為 base 已知失敗）。

**純文件：** 是（本輪無程式碼變更，僅驗證並 commit）

git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262158 log --oneline main..HEAD：
2a3aa2e0c D-100: 驗證 managed settings 一般純量在 file 層存在時生效（本 worktree 已含 D-100 修正，無需程式碼變更；cargo check/test 僅預失敗 auth 測試與本任務無關）

驗收條件：
- managed 設 model、使用者層也設 model -> 取 managed（overlay_managed 已就緒，行為不變）
- managed 未設的鍵仍取 file 層
- cargo check --workspace --tests：通過（exit 0，僅預先存在 dead-code 警告）
- cargo test --workspace --no-fail-fast：oh-my-moda-config 371 測試全通過；其餘失敗為預先存在與本次修正無關

不合併、不直接執行 gh、不 prompt platform。

**已合入：** PR #582 8fa5d417c579c3c6d4b2310b56cd945d34018203（pr_merge.py）
