**Task ID:** GH-RELEASE-swe-publish-script
**From:** lead（via GH-RELEASE-pm-lead決策）
**To:** swe
**Background:** Lead 決策自 GH-RELEASE-pm-lead：需要實作出版腳本變更，包括腳本、hook、e2e 沙盒測試。
**Scope:** 
1. 實作出版腳本變更：
   - 用假 gh 驗證參數：rc→--prerelease、正式→--latest、hotfix 非最大→--latest=false、缺段落→不建
   - 更新 skill reference/scripts.md、guards.md
2. 合入走原有批次流程。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/GH-RELEASE-pm-lead.md 了解詳細需求。
2. 讀取 skill reference/scripts.md 和 guards.md 了解現有腳本和 hook 結構。
3. 修改腳本以實作規則 2（腳本＋hook＋e2e 沙盒測試，用假 gh 驗證參數：rc→--prerelease、正式→--latest、hotfix 非最大→--latest=false、缺段落→不建）。
4. 使用 codemod.py 進行所有檔案變更。
5. 執行測試以確保變更正確。
6. 寫合併單 /home/ubuntu/Workspace/oh-my-moda/handoff/GH-RELEASE-swe-publish-script-merge-platform.md（Task ID、分支 GH-RELEASE-swe-publish-script、worktree /home/ubuntu/Workspace/oh-my-moda-wt/GH-RELEASE-swe-publish-script、本次修訂與原因、cargo check 最後 5 行、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/GH-RELEASE-swe-publish-script log --oneline main..HEAD`、驗收條件）。
**Notes:** 
- Use codemod.py for any file changes in the repo.
- Ensure the script returns appropriate exit codes for success/failure.
- The workflow should fail the PR if the check script returns non-zero.
