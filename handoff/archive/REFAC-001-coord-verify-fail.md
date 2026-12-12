**Task ID:** REFAC-001-coord
**來源：** 任務分支 `REFAC-001-coord` 的 PR #45 merge-guard FAIL（head 3132146db00abdcb9e4a7bc2b67bd9453cd5b0bb），PR https://github.com/wusung/oh-my-moda/pull/45
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 4806 行（新增 4795）：oh-my-moda/crates/oh-my-moda-config/src/settings.rs(-1367) oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs(-977) oh-my-moda/crates/oh-my-moda-config/src/permission.rs(-908)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REFAC-001-coord` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
