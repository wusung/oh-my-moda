**Task ID:** D-046
**PR:** #1061 https://github.com/wusung/oh-my-moda/pull/1061
**分支：** D-046-swe-20262724
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-20262724
**Head：** 11c75c69305eca888b878b78ff762fca2ce57467
**標題：** D-046: --session-id 取用不符 task 會話前先唯讀載入、檢查 task 再更新 runs/last_used_unix
**開立：** task_pr.py 2026-12-31 09:04:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-046：被拒絕的 `--session-id`（及 `--continue`、`--resume`）會話不再留下 runs 累計、last_used_unix 更新的錯誤使用紀錄。

變更：
- crates/oh-my-moda-cli/src/app.rs：新增 `load_checked_and_mark_used`，先唯讀 `read_existing`、再 `require_task_match`（fail-closed，exit 2），task 通過後才 `load_existing` 標記使用過（runs +1、last_used_unix 更新）並 persist；--session-id / --continue / --resume 取用點統一改用；抽出 `apply_name_and_pr`。
- crates/oh-my-moda-agent/src/cli_session_store.rs：新增 lib 測試驗證 read_existing 不異動檔、load_existing 會標記使用過。
- CLI 整合測試 d046_session_id_task_mismatch：跨 task exit 2 且 session 檔內容不變；同 task runs 累計。
- docs/notes/swe/D-046.md：做法與測試結果。

測試結果（QUICK PASS）：
- quick_test.py test oh-my-moda-agent --lib：1502 passed（run 52874998073）
- quick_test.py test oh-my-moda-cli d046_：2 passed（run 52875328081）
- module_lint：MODULE-LINT OK 1557

commit：11c75c693
TASKPR OPEN
