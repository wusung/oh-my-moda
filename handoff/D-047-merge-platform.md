**Task ID:** D-047
**PR:** #1062 https://github.com/wusung/oh-my-moda/pull/1062
**分支：** D-047-swe-20262727
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-047-swe-20262727
**Head：** 4745c705a1ad8f374523a44d825a4bc76fea7f25
**標題：** D-047: 補 session/task 對應失敗閉鎖測試（僅加測試，不改實作）
**開立：** task_pr.py 2026-12-31 10:57:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
D-047 補 session／task 對應失敗閉鎖（fail-closed）的自動化測試，僅加測試，不改實作。

## 做法
- `oh-my-moda/crates/oh-my-moda-agent/src/session_task.rs`：移除檔內 `#[cfg(test)] mod tests { … }`（超過 inline 30 行上限），改為 `#[cfg(test)] mod tests;`；測試（`task_from_cwd`、`task_compatible` 含 `task=None` 相容、`validate_task_correspondence`）搬至 `session_task/tests.rs`。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d047_session_task.rs`（新檔）：CLI 整合測試，自包含隔離的 HOME／OMMD_SESSIONS_DIR／cwd（SA-204-swe-ommd / SA-205-swe-ommd 推導出不同 task），流量走本機 echo mock，不碰真端點與真憑證：
  - `--session-id <uuid>` 跨任務復用 → exit 2，fail-closed「does not match … refusing cross-task session reuse」
  - `--resume <uuid>` 跨任務復用 → exit 2，fail-closed
  - `--resume <name>` 跨任務（任務不相容的同名 session）→ 被 `filter_task_compatible_sessions` 過濾後 exit 2
  - `--continue` 不會載入不同任務目錄下的會話 → rc=1「no recent session to continue」
  - 每項皆有同任務對照，避免會話未存成功時測試誤通過。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：依字母序新增 `mod d047_session_task;`。
- `docs/notes/swe/D-047.md`：做法與測試結果。

## 驗收證據
- `module_lint`：`MODULE-LINT OK 1558`；baseline 未調高。
- `quick_test.py test oh-my-moda-cli d047_session_task` (GitHub run 52880711612)：`QUICK PASS`；`test result: ok. 4 passed; 0 failed; 0 ignored; 3226 filtered out; finished in 0.16s`。

## 異動檔案
- `oh-my-moda/crates/oh-my-moda-agent/src/session_task.rs`（改：移除 inline tests → `mod tests;`）
- `oh-my-moda/crates/oh-my-moda-agent/src/session_task/tests.rs`（新：單元測試）
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d047_session_task.rs`（新：CLI 整合測試）
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`（改：登記 mod d047_session_task）
- `docs/notes/swe/D-047.md`（新）

最後一行：TASKPR OPEN

**已合入：** PR #1062 ab57a9f78a80a8743891b49da3491b75b5ee459b（pr_merge.py）
