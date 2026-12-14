**Task ID:** PR-PER-TASK-swe-pr-check-merge-platform
**From:** lead（via PR-PER-TASK-design-lead決策）
**To:** swe
**Background:** PR-PER-TASK-swe-pr-check 完成後需要創建合併單以合入 main
**Scope:**
1. 創建合併單 handoff/PR-PER-TASK-swe-pr-check-merge-platform.md
2. 內容包含：
   - Task ID: PR-PER-TASK-swe-pr-check-merge-platform
   - 分支: PR-PER-TASK-swe-pr-check
   - 工作樹: /home/ubuntu/Workspace/oh-my-moda-wt/PR-PER-TASK-swe-pr-check
   - 本次修訂與原因: 實作 PR 检查工作流，包括 .github/workflows/pr-check.yml 和 scripts/py/pr_check.py
   - cargo check 最後 5 行
   - git log main..HEAD
   - 驗收條件: PR check 工作流正常運行且能正確執行 merge-guard.sh 的等效檢查

**Steps:**
1. 確認 .github/workflows/pr-check.yml 和 scripts/py/pr_check.py 正確創建
2. 運行腳本測試基本功能
3. 提交變更
4. 創建此合併單
5. 等待 platform 批次處理

**Notes:**
- 使用 codemod.py 進行所有檔案變更
- 確保腳本返回適當的 exit codes
## 封存（lead，2026-12-10）
理由：沒有對應的 worktree 或分支，且 main 上無該任務的程式碼 commit，判定為過期單。
