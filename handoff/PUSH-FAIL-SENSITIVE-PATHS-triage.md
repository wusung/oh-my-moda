**Task ID:** PUSH-FAIL-SENSITIVE-PATHS
**From:** coordinator
**To:** lead
**Assignee:** lead
**Background:** push main 到 GitHub 失敗，PUSHPOLICY DENY 對 scripts/py/pr_lib.py 和 scripts/py/task_pr.py 這兩個敏感路徑。這兩個檔案位於 scripts/py/，屬於 push_policy.py 的 PUSH_ONLY_PREFIXES（scripts/py/pr_policy.py:53），須走 PR 工作流而不可直接推 main。變更已 commit 至 main（commit 805b6bee task_pr/pr_lib: 支援非純數字 Task ID），但 origin/main 尚未同步，push 被擋。
**Scope:** 將 scripts/py/pr_lib.py、scripts/py/task_pr.py 的變更移入獨立分支，經由 task PR 工作流合併到 main，然後 push main。不 fetch／pull／force。不涉及憑證，不涉及改寫歷史，不需【上報使用者】。
**Acceptance Criteria:**
- 建立獨立分支包含這兩個檔案的變更（避免夾帶其他已 commit 內容）
- python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開 task PR（<TaskID> 由 lead 指派）
- Review tab 審查通過後，platform 執行 pr-merge.sh 合併（merge commit）
- pr-land.sh 同步到 main
- push-remote.sh 推 main，回傳 PUSH OK
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/PUSH-FAIL-SENSITIVE-PATHS-triage.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/scripts/py/push_policy.py 確認敏感路徑規則（已驗證：PUSHPOLICY DENY，原因「流程腳本／規則（須走 PR）」）
2. Read /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_policy.py 確認 PUSH_ONLY_PREFIXES 包含 scripts/py/
3. 建立獨立分支，將 scripts/py/pr_lib.py 和 scripts/py/task_pr.py 的變更移入（<TaskID> 需由 lead 指派）
4. 執行 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開 task PR（推分支、開 PR、寫 PR 紀錄；不手寫合併單、不直接執行 gh）
5. 等待 review tab 審查通過，platform 執行 pr-merge.sh 合併
6. pr-land.sh 同步到 main
7. push-remote.sh 推 main，確認 PUSH OK
**Notes:** 不 fetch／pull／force。涉及憑證或改寫歷史請以【上報使用者】送 coordinator。主 tree 尚有其他角色未提交的 handoff 檔案變更，不得碰觸。
