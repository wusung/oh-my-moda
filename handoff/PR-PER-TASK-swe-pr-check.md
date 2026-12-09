**Task ID:** PR-PER-TASK-swe-pr-check
**From:** lead（via PROMOTE-STALE-VERDICT-lead? actually from lead decision）
**To:** swe
**Background:** Lead decision from PR-PER-TASK-design-lead: need to move merge-guard.sh rules to PR checks workflow (.github/workflows/pr-check.yml) and implement checking script.
**Scope:** 
1. Create .github/workflows/pr-check.yml that runs on pull_request and executes scripts/py/pr_check.py.
2. Create scripts/py/pr_check.py that implements the checks currently in merge-guard.sh:
   - crates/ 外的 .rs 檔有新增／修改 → FAIL
   - crates/ 與 Cargo.* 完全沒有改動 → FAIL（unless合併單有「**純文件：** 是」）
   - crates/ 淨刪除 > 150 行，且刪除行數 > 新增行數 → FAIL（unless合併單有「**大量刪除：** <理由>」）
   - 出版線修正分支（RELEASE-v<X.Y.Z>-<slug>、<key>-backport-v<X.Y.Z>）：改到 .github/、scripts/，或非新增檔單檔增刪 > 300 行 → FAIL
   - 新增 bash 邏輯（scripts/py/bash_lint.py，merge-base..分支、生效時間後的非 merge commit）→ FAIL
**Steps:**
1. Read the existing merge-guard.sh to understand the exact checks.
2. Create .github/workflows/pr-check.yml with appropriate CI that runs on PR and calls the check script.
3. Create scripts/py/pr_check.py that implements the logic and returns appropriate exit code.
4. Test the workflow by committing a test PR (optional).
5. Update the PR-PER-TASK-design-lead.md Reply to indicate the work is done.
**Notes:** 
- Use codemod.py for any file changes in the repo.
- Ensure the script returns 0 on success, non-zero on failure with reason printed.
## Reply
/home/ubuntu/Workspace/oh-my-moda/handoff/PR-PER-TASK-swe-pr-check.md
