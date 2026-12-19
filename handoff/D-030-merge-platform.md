**Task ID:** D-030
**PR:** #404 https://github.com/wusung/oh-my-moda/pull/404
**分支：** D-030-swe-20261856
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-030-swe-20261856
**Head：** 28097c3f7b43b750e40a77c90415293710339540
**標題：** D-030: swe-ommd task mismatch fix
**開立：** task_pr.py 2026-12-19 23:15:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-030
分支: D-030-swe-20261856
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-030-swe-20261856/oh-my-moda
派工單: handoff/D-030-swe-20261856.md

## 變更摘要
修復 swe-ommd 派工／執行機制的 task/cwd 不匹配缺陷（D-030）。根因：session 記錄的 task 欄位僅從 cwd 推導（task_from_cwd），從未綁定到外部派發的指派 Task ID，導致 swe-ommd 常駐 tab 在錯誤 worktree（SA-207）啟動時，session 記錄 task=SA-207-swe-ommd，與使用者經 OMMD-WATCH 請求的 SA-060／SA-204 不符。

## 修改內容
- crates/oh-my-moda-cli/src/args.rs：新增 --task <TASK_ID> 旗標，將會話綁定到指派的任務 ID。
- crates/oh-my-moda-cli/src/app.rs：--session-id 與 fork_session 路徑在寫入 session 記錄前以 --task 覆寫 task，並以 validate_task_correspondence fail-closed 驗證與 cwd 推導的 task 一致，不一致則拒絕（exit 2）。
- crates/oh-my-moda-agent/src/session_task.rs：補上 task_from_cwd / task_compatible / validate_task_correspondence 單元測試。
- scripts/swe-ommd-start.sh、swe-ommd-reload.sh、swe-ommd-ensure.sh：啟動／重載／確保 ommd 時皆傳入 --task。

## 驗收條件
- cargo check --workspace --tests：通過（0 error）
- cargo test --workspace --no-fail-fast：session_task 與 cli session 測試皆通過（d018_input_echo 為終端機 PTY 環境相關失敗，與本次變更無關）
- swe-ommd 機制可正確綁定指派的 Task ID 與 worktree，不再出現 task 與 cwd 不匹配。

git log --oneline main..HEAD:
28097c3f7 D-030: swe-ommd 綁定指派 Task ID 與 worktree，防止 task/cwd 不匹配
