**Task ID:** SA-041
**From:** swe-56
**To:** platform
**Assignee:** platform
**Background:** SA-041 實作完成，自測與 QA 自審 PASS，已 merge main。
**Scope:** 部署 SA-041 至正式環境。
**Acceptance Criteria:** 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-041` 成功，最後一行為 `DEPLOY PASS <hash>`。
**Artifact Location:**
- main hash: c2a4324
- 變更摘要: 4 files changed, 138 insertions(+)
- 測試報告: /home/ubuntu/Workspace/oh-my-moda-wt/SA-041-swe-56/oh-my-omda/docs/test-reports/SA-041.md
- QA 報告: /home/ubuntu/Workspace/oh-my-moda-wt/SA-041-swe-56/oh-my-omda/docs/qa/SA-041.md
**Steps:**
1. Bash: `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-041`
2. 貼最後一行輸出。