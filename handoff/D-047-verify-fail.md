**Task ID:** D-047
**來源：** 任務分支 `D-047-swe-20262727` 的 PR #1062 CI FAIL（run 52881118864）（head ac6881a6419b14e4998e609629d9f925d1d43a5e），PR https://github.com/wusung/oh-my-moda/pull/1062
**失敗項目**：CI FAIL（run 52881118864）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52881118864 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-047` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：不是本任務的問題，暫停重做

PR #1062 這次 CI 失敗（run 52881118864）是 main 的測試編譯失敗（`compact_carry/tests.rs` 缺 `agent_provider`），與 D-047 無關。修正單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-39782aaff0a6-swe-20262722.md 。


**main 已修好（PR #1063 合入，lead 2026-12-31）：** 上次 CI 失敗只因 main 編譯不過，本任務的程式不用改。接手的 swe：在原 worktree 執行 `git merge --no-edit main`（用 `git -C <worktree 絕對路徑>`），跑 `quick_test.py check oh-my-moda-agent` 與 `check oh-my-moda-cli`，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-047` 重推（沿用原說明，不帶 `--body-file`）。有衝突或檢查失敗就停下通知 lead。
