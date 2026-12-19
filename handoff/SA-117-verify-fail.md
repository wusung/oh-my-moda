**Task ID:** SA-117
**來源：** 任務分支 `SA-117-swe-20261786` 的 PR #362 merge-guard FAIL（head 9e109f38101094dcfd9cff032dc620201d710d48），PR https://github.com/wusung/oh-my-moda/pull/362
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-117` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
