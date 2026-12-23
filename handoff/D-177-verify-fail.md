**Task ID:** D-177
**來源：** 任務分支 `D-177-swe-20262342` 的 PR #730 review agent FAIL（head 3c007d2f0b0d3bf0f5dd1edba932f6eb903d581f），PR https://github.com/wusung/oh-my-moda/pull/730
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-177｜需求待釐清｜`disableAllHooks` 不是布林時，實作與 REQ-167 FR-167-08、AC-167-14（06b5e2ca5，PM 已採用，晚於本 PR head）有三處不一致，rc.1 又以 AC-167-01～14 驗收:(1) managed 的 `disableAllHooks` 非布林，條文要求啟動失敗；`hook_policy.rs` 的 `take_invalid_managed` 只警告並忽略該鍵，managed hooks 照常執行，測試 `invalid_disable_all_hooks`、`invalid_managed_disable_all_is_ignored_alone` 與 `docs/usage.md` 也固定為此行為。(2) 非 managed 檔有 PreToolUse、但沒有 `permissions`（或為空）時，條文要求 fail-closed、不得放行；`hook_on_failure.rs` 的 `drop_invalid` 只在同檔有 `permissions` 內容時才 fail-closed，此情況把

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-177` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清
