**Task ID:** D-054
**PR:** #1064 https://github.com/wusung/oh-my-moda/pull/1064
**分支：** D-054-swe-20262731
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-054-swe-20262731
**Head：** 00ab79f1a94d850502a8d08af9699da78ee9f232
**標題：** plugin install 測試的偶發失敗已由 D-129 修正，補驗證紀錄
**開立：** task_pr.py 2026-12-31 10:27:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是

D-054 swe-ommd 任務 PR

## 摘要
`commands::plugin::install::tests` 在 `cargo test --workspace` 平行執行時偶發失敗（失敗測試名稱不固定，例 `install_command_exit_one_sets_command_failed`、`run_install_commands_aggregates_any_failure`），單獨跑 9/9 通過。

## 根因
已由已併入 main 的 D-129（commit `58e547eb7`）修正：`commands::mcp::tests` 切換行程全域 `env::current_dir()` 與 plugin install 測試以 `sh -c` 執行命令並行時，`sh` 在 stderr 印出 `getcwd` 錯誤，使 `commandPrinted` 誤判為 true。D-129 以 `TEST_CWD_MUTEX` 序列化 cwd 變更；`plugin/install/tests.rs` 所有會啟動 `sh` 的測試已以 `lock_cwd()` 持同一把鎖。

## 變更
僅新增 `docs/notes/swe/D-054.md`（做法、根因定性、測試結果）。無產品碼、無測試碼變更。

## 驗證
- `git merge-base --is-ancestor 58e547eb7 HEAD` → 0（D-129 修正已含於本分支）
- `cargo check -p oh-my-moda-cli --tests` → 通過
- `python3 -I scripts/py/module_lint.py` → MODULE-LINT OK
- `cargo test -p oh-my-moda-cli --bin ommd plugin::install::tests -- --test-threads=16` 連跑 25 輪：每輪 10 passed / 0 failed，共 250 次執行零失敗
- 完整 bin 目標 1 輪：install 與 mcp 測試全通過；另有 4 項 `auto_mode::tests::reset_*` 失敗，不在本任務範圍，原因未查

本機未能重現原回報的偶發失敗（D-129 修正已併入，本分支為其子代）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1064 8d0049338d1af3d8f9a0933a18f864e0d201a6aa（pr_merge.py）
