**Task ID:** SA-347
**來源：** 任務分支 `SA-347-swe-20262614` 的 PR #974 CI FAIL（run 52497414827）（head 3322be4cdee1e4c73c51a5a424bf942f229f9d1d），PR https://github.com/wusung/oh-my-moda/pull/974
**失敗項目**：CI FAIL（run 52497414827）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d151_mcp_env_expand::ac299_14_writes_keep_the_original_text run=52497414827 base=52440096640

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-347` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
