**Task ID:** SA-336
**來源：** lead 判讀 PR #958 的 CI（head 1d946734b1788bf08f1b16ba2b18f1202b657938）：`lint` 與 `windows-build` 失敗
**退回原因：** CI 失敗（2 項，都是小改）

**分類：** 實作缺陷

## 修正（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262585，沿用分支 SA-336-swe-20262585）

1. **先併 main：** `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262585 merge main`。lead 試算沒有衝突。lint 只在合併後失敗，不併就看不到。
2. **lint：** 合併後 `oh-my-moda-config/src/settings/layer_merge.rs::merge_candidates` 為 102 行，上限 100。
   做法：在 `oh-my-moda-config/src/settings/layer_merge/sandbox.rs` 加一個函式，把下列三段連續的沙箱處理搬進去，順序不變：`strip_locked_project`（`sandbox_locked` 且為專案檔時）、`strip_policy_allowlist`、`strip_project_preset`。`merge_candidates` 只留一行呼叫。行為不得改變；三個步驟原有的註解（FR-073-09、SA-336、SA-340）一起搬。不要調高 `scripts/module-baseline.json`。
3. **windows-build：** `oh-my-moda-agent/src/tool/sandbox/unsupported.rs::prepare` 補第 4 個參數 `_: oh_my_moda_config::settings::PermissionMode`，與 `tool/sandbox.rs:213` 的呼叫一致。其他非 Linux 替身 lead 已檢查，都齊全。
4. **筆記：** `docs/notes/swe/SA-336.md` 加兩點：改 `#[cfg(target_os = "linux")]` 模組的函式簽名時要同時改 `unsupported.rs`；開 PR 前先併 main 再跑 module_lint。

## 驗證

- 在 worktree 根目錄跑 `python3 -I scripts/py/module_lint.py`，要是 OK。
- 在 GitHub 跑 config `--lib sandbox`、config `--lib layer_merge`、cli `sa336_`、cli `sa317_`，附 run 編號與通過數（0 項或 SKIPPED 不算）。
- 之後執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-336`。不用等 lead 審查合併 commit，lead 會在 PR 上核對。
- 重開後確認 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-336-merge-platform.md` 仍有 `**暫緩合併：**` 行；不要移除，由 lead 實測後處理。

### lead 審查：cb213851d、cd7ad427e（2026-12-29）

**通過，可以更新 PR #958。** 合併 commit 與自動合併結果相同，沒有夾帶改動；`strip_project_sandbox` 的順序與條件和原本一致；`unsupported.rs::prepare` 已補第 4 個參數。lead 重跑 module_lint OK 1242，與目前 main 沒有衝突。GitHub 結果：`sa336_` 13 passed、1 ignored（run 52436554507），`layer_merge` 82 passed（52436401918），`sandbox` 42 passed（52436229124）。

- 用 `task_pr.py open SA-336` 更新 PR。PR 紀錄中的 `**暫緩合併：**` 那一行**保留**，由 lead 用新的 CI 執行檔實測後移除。
- 開 PR 前結束自己的背景工作。

### lead 補充：還有第三項 CI 失敗（2026-12-29）

（head cd7ad427e79d08f4a4a4275ece52c10976902c0f）PR #958 在舊 head `1d946734b` 的 `build-test`：5991 項中 1 項失敗，新 head 沒有改到，會再失敗。

- **失敗：** `oh-my-moda-config::it d280_command_guard::no_direct_command_new_outside_exceptions`，`crates/oh-my-moda-agent/src/tool/sandbox/net/launcher.rs:65` 直接呼叫 `Command::new`。
- **修法：** 改用 `sensitive_command(program)`，緊接著 `.envs(std::env::vars_os())`，再設 proxy 變數。原因寫進註解：啟動程式的環境已由 ommd 在啟動 bwrap 前移除金鑰，留下的是設定明確給命令的值；`sensitive_command` 會再移除一次，所以要補回目前環境，行為才與沒有隔離網路時相同。**不要**把 `launcher.rs` 加進例外清單。
- **測試：** GitHub 跑 `oh-my-moda-config` 的 `d280_`、cli 的 `sa336_`。通過後 commit，再以 `task_pr.py open SA-336` 更新 PR，`**暫緩合併：**` 那一行保留。

### lead 審查：0f5b4d036（2026-12-29）

**通過。** `launcher.rs` 改用 `sensitive_command` 後補回目前環境，註解清楚，沒有增加例外。module_lint OK 1242。GitHub 的 `d280_`、`sa336_` 通過後就以 `task_pr.py open SA-336` 更新 PR #958，`**暫緩合併：**` 那一行保留。
