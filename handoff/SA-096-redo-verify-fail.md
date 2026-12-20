**Task ID:** SA-096-redo
**來源：** 任務分支 `SA-096-redo-swe-20261848` 的 PR #400 merge-guard FAIL（head 24d2a1552a2d82b8d04694bd5e53e174deabf2e8），PR https://github.com/wusung/oh-my-moda/pull/400
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096-redo` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
