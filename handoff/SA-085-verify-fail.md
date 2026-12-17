**Task ID:** SA-085
**來源：** 任務分支 `SA-085-swe-20261499` 的 PR #212 merge-guard FAIL（head 881ce95ccbd30c69896fb7f150dda9317e6ddb66），PR https://github.com/wusung/oh-my-moda/pull/212
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-085` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #258 CI FAIL（run 49943342132）（head 30aecce470d22c39a5ebfc5372193e354140e2bb）
**來源：** 任務分支 `SA-085-swe-2026160` 的 PR #258 CI FAIL（run 49943342132）（head 30aecce470d22c39a5ebfc5372193e354140e2bb），PR https://github.com/wusung/oh-my-moda/pull/258
**失敗項目**：CI FAIL（run 49943342132）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 doctor::doctor_prints_all_required_check_sections run=49943342132 base=49924213678

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-085` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
