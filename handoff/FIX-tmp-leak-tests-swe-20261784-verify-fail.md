**Task ID:** FIX-tmp-leak-tests-swe-20261784
**來源：** 任務分支 `FIX-tmp-leak-tests-swe-20261784` 的 PR #364 merge-guard FAIL（head e723b5c4bb300ea8d01c9f4e625cf1fba90073d9），PR https://github.com/wusung/oh-my-moda/pull/364
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 573 行（新增 457）：oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-46) oh-my-moda/crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs(-42) oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs(-36)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open FIX-tmp-leak-tests-swe-20261784` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## Reply
**Done：** 檔名用了分支名，推進器規則 10 找不到；coordinator 已轉為 handoff/FIX-tmp-leak-tests-verify-fail.md，2026-12-19 由 swe-20261791 接手修正。

## 重驗：PR #364 merge-guard FAIL（head 521eec62faa31ad96d49b47597a57808f0e2ab3d）
**來源：** 任務分支 `FIX-tmp-leak-tests-swe-20261784` 的 PR #364 merge-guard FAIL（head 521eec62faa31ad96d49b47597a57808f0e2ab3d），PR https://github.com/wusung/oh-my-moda/pull/364
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 573 行（新增 457）：oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-46) oh-my-moda/crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs(-42) oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs(-36)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open FIX-tmp-leak-tests-swe-20261784` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
