**Task ID:** SA-444
**來源：** 任務分支 `SA-444-swe-20262796` 的 PR #1217 merge-guard FAIL（head f0578ca7fce2ec51f84ca6359b5066153cf7f46d），PR https://github.com/wusung/oh-my-moda/pull/1217
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/ACC-IMPACT-20270101-rel-triage.md handoff/ACCEPT-deployed-unjudged-20270101-qa.md handoff/CALLSITES-inflight-lead.md handoff/CC-PROBE-20270101-sa.md handoff/CC-probe-batch-sa.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> crates/ 淨刪除 6280 行（新增 1739）：oh-my-moda/crates/oh-my-moda-config/data/provider-catalog/approved.json(-336) oh-my-moda/crates/oh-my-moda-cli/tests/it/sa415_param_rules.rs(-289) oh-my-moda/crates/oh-my-moda-config/data/provider-catalog/catalog.jsonl(-286)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-444` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
