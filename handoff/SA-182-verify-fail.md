**Task ID:** SA-182
**來源：** 推進器（pr_pump.py scan）：分支 `SA-182-swe-20262675` 的 PR #1024 與 main 衝突（head 5294209a663b3ef7f4b78260f9bd7512470a8000），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-20262675 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-20262675 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-20262675 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-182` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### lead 裁決（取代上面的「建議修正點」，2026-12-30）

- 衝突只有 `oh-my-moda/crates/oh-my-moda-config/src/path_rules/matcher.rs`（與 PR #1023 SA-322 同改），解法 lead 已寫成腳本並試編譯過。**不要自己 merge、不要手動解衝突、不要改程式。**
- 工作目錄 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-swe-20262675`。用 Bash tool、`run_in_background=true` 執行**一次** `bash /tmp/lead-m322/run-merge2.sh 182`。它會併入 main、解衝突、commit、檢查，再以 `quick_test.py test` 在 GitHub 跑測試。不要啟動第二份。
- 等背景工作結束。最後一行 `SA182-MERGE ALL PASS` 才算完成；出現 `STOP`、`BAD` 或 `HAS FAILURES` 時貼完整輸出，不改程式、不重跑。
- 完成後用 `herdr agent prompt` 通知 lead，附 commit hash 與每組通過數。**lead 在本單寫「可以推送」之前不執行 `task_pr.py`**，推進器催也不用理。
