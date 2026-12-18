**Task ID:** D-027
**PR:** #307 https://github.com/wusung/oh-my-moda/pull/307
**分支：** D-027-swe-20261680
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680
**Head：** 94e301a760a348a5f4bb67a71e8249abda4bfa19
**標題：** 修復 SA-078 session/task 對應缺陷（D-027）
**開立：** task_pr.py 2026-12-18 09:42:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
修復 SA-078（swe-ommd session/task 不匹配）缺陷（D-027，swe-20261680）。

## 變更
- 新增 `crates/oh-my-moda-agent/src/session_task.rs`：提供 `task_from_cwd` / `task_compatible` / `validate_task_correspondence`，fail-closed 驗證 session task 與 cwd task 對應；`session.task = None`（舊記錄）不阻擋，由既有 cwd/name 隔離保護。
- `crates/oh-my-moda-agent/src/cli_session_store.rs`：`SessionRecord` 加 `task: Option<String>` 欄位（#[serde(default)]），`load_or_create` 寫入 task。
- `crates/oh-my-moda-cli/src/session.rs`：加同樣 `task` 欄位；`most_recent_for_cwd` 加 `task_compatible` 篩選。
- `crates/oh-my-moda-cli/src/app.rs`：`--session-id` 復用現有 session 時 `validate_task_correspondence`（失敗 exit 2）；`--resume <name>` 經 `task_compatible` 過濾；`fork_session` 建立新 record 時寫入 task。
- `crates/oh-my-moda-agent/src/lib.rs`：加 `pub mod session_task;`。

## 驗證
- `cargo check --workspace --tests`：通過，無新增 warning。
- `cargo test --workspace --no-fail-fast`：全區測試全部通過（0 失敗）。

## 分支
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-027-swe-20261680/oh-my-moda
- Commit：94e301a76（D-027-swe-20261680）
- 未合入 main，待 review／merge 流程。
