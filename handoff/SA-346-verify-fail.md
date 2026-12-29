**Task ID:** SA-346
**來源：** 任務分支 `SA-346-swe-20262662` 的 PR #1013 CI FAIL（run 52617545487）（head 3d3bbf85a0e65d23e0dc23ab5667ef7b85b32f43），PR https://github.com/wusung/oh-my-moda/pull/1013
**失敗項目**：CI FAIL（run 52617545487）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 req285_ac14_exit::req285_ac14_big_then_small_sigterm run=52617545487 base=52588039204

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-346` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（取代「建議修正點」）：CI 失敗與本任務無關，不要改碼

- 失敗的 `req285_ac14_big_then_small_sigterm` 是終端縮小時 Enter 可能卡住的既有缺陷，與 hook matcher 無關，另開任務修正。
- 只做一件事：在原 worktree 用 Bash tool 以 `run_in_background=true` 執行 `bash /tmp/lead-346/run3.sh`。它會併入 main、確認本任務的改動與核准版本相同、跑相關測試，全部通過才更新 PR #1013，CI 會隨新 head 重跑。
- 證據：最後一行是 `SA346-R3 DONE`，且有一行 `TASKPR OPEN`。出現 `STOP`、`BAD` 或 `HAS FAILURES` 就貼完整輸出通知 lead，不改程式、不改測試、不重跑。
