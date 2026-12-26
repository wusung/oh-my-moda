**Task ID:** D-198
**來源：** 推進器（pr_pump.py scan）：分支 `D-198-swe-20262320` 的 PR #715 與 main 衝突（head ccfb02962b837e3c37afac8034176bd24065b650），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-198-swe-20262320 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-198-swe-20262320 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-198-swe-20262320 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-198` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

## 重驗：驗收實測 AC-308-11、AC-308-12 FAIL（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-198.md`，部署 ommd @ a72de298b）
**來源：** qa 實測；判定與根因見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-198-queue-triage.md`
**失敗項目：** 工具執行期間排入的 m1、m2 另起一回合（未隨工具結果送出），完成摘要 2 列；`/compact` 為 Unknown command，m1、m3 各自獨立請求。

**修正要求：**
1. AgenticLoop 工具結果組裝完成後、下一次模型請求前，取出排隊中的一般訊息，與 tool_result 放入同一則 user 請求；寫入會話紀錄與畫面；該回合只印一列完成摘要（`crates/oh-my-moda-agent/src/loop_.rs` 工具結果段，`loop_/user_messages.rs`）。
2. 斜線命令不在工具期間處理，回合結束後執行（FR-308-11）。
3. 互動模式 `/compact` 接到既有壓縮實作（`history/compaction.rs`，`tool/skill/cli_commands.rs` 已列名稱）。

**驗證（必做，貼實跑輸出）：**
1. 測試：工具期間排入 m1、m2 → 下一請求含 tool_result、m1、m2，一列完成摘要。
2. 測試：排入 m1、`/compact`、m3 → m1、m3 隨工具結果送出，`/compact` 回合結束後執行。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 D-198 #11、#12、#14。

**分類：** 實作缺陷
