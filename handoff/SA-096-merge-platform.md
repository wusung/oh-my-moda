**Task ID:** SA-096
**PR:** #275 https://github.com/wusung/oh-my-moda/pull/275
**分支：** SA-096-swe-20261604
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
**Head：** b3fdb5bc4f8660b7963934055416a8ec002e2eea
**標題：** SA-096: 實作 Status line
**開立：** task_pr.py 2026-12-17 18:32:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 實作 Status line（REQ-076）

變更：
- 新增 `settings/statusline.rs`：statusLine 設定區段（type/command/padding/refreshInterval/hideVimModeIndicator），refreshInterval 下限 1。
- 新增 `commands/statusline.rs`：`ommd statusline <描述>` 產生腳本並寫入 statusLine；`delete|clear|remove` 移除。
- 登記進 `settings.rs`、`args.rs` Commands enum、`app.rs` 分dispatch、`commands/mod.rs`。
- 新增單元測試（設定解析、寫入/移除 settings、腳本產生、refreshInterval 下限）。

驗證（worktree 本機）：
- cargo check --workspace--tests：EXIT=0
- cargo test --workspace--no-fail-fast：TEST_EXIT=0
- module_lint：LINT_EXIT=0，未引入新違規

commit b3fdb5bc（訊息含 SA-096）。

不合併、不直接執行 gh，由 pr-merge.sh 以 gh pr merge 合入 main。
