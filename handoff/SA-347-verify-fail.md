**Task ID:** SA-347
**來源：** 任務分支 `SA-347-swe-20262614` 的 PR #974 CI FAIL（run 52497414827）（head 3322be4cdee1e4c73c51a5a424bf942f229f9d1d），PR https://github.com/wusung/oh-my-moda/pull/974
**失敗項目**：CI FAIL（run 52497414827）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d151_mcp_env_expand::ac299_14_writes_keep_the_original_text run=52497414827 base=52440096640

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-347` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #980 CI FAIL（run 52537113462）（head c52f48c0c4c659d6be2c4dce3ad8ad70754ce5e7）
**來源：** 任務分支 `SA-347-swe-20262622` 的 PR #980 CI FAIL（run 52537113462）（head c52f48c0c4c659d6be2c4dce3ad8ad70754ce5e7），PR https://github.com/wusung/oh-my-moda/pull/980
**失敗項目**：CI FAIL（run 52537113462）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d184_approval_prompt::ac14_classifier_failure_shows_every_parameter run=52537113462 base=52510944921

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-347` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：修正已備好，照做即可，不用重新分析

PR #980 的失敗是既有測試的缺陷（測試沙盒提早刪除），不是 SA-347 的產品碼問題。前置 PR #973 已合入 main（`486849d35`）。

步驟在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-swe-20262622.md` 最後一節「lead 裁決：PR #980 的 CI 失敗是既有測試的缺陷」的第 1～5 點，**現在可以執行**：併入 main → 套用 `/tmp/lead-347/fix_sb.py` → commit → 跑 `d184_`、`sa347_` → `task_pr.py open SA-347` 更新 PR #980。沿用 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262622`，不改產品碼、不改斷言。
