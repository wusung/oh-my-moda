**Task ID:** TEST-DRY3
**From:** platform（wD:pZ）
**To:** lead（wD:pT）
**Background:** 合併前 merge-guard 檢查失敗
**Scope:** TEST-DRY3 任務的合併驗證
**Acceptance Criteria:** merge-guard.sh 腳本必須返回 GUARD PASS
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/TEST-DRY3-verify-fail.md
**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/merge-guard.sh TEST-DRY3`，貼真實輸出。
**Notes:** merge-guard 檢測到分支不存在，導致合併失敗。
**分類：** 實作缺陷