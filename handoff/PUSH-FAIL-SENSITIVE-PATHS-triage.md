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

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** PUSHPOLICY DENY 為預期防護，非誤判。scripts/py/pr_lib.py 與 scripts/py/task_pr.py 位於 scripts/py/，命中 pr_policy.py push 類別 PUSH_ONLY_PREFIXES（pr_policy.py:53），push_policy.py 在 origin/main..main 範圍偵測到敏感路徑變更，於 push-remote.sh:80 回傳 DENY exit 1。變更已 commit 至本機 main（805b6bee task_pr/pr_lib: 支援非純數字 Task ID）但 origin/main 尚未同步。非憑證（未觸發 gitleaks）、非改寫歷史（僅本機 main 有新增 commit 尚未推送）、不需【上報使用者】。修正：將這兩個檔案的變更從本機 main 移出（revert 805b6bee），先推乾淨的 main；再建立 task PR 分支重新引入變更，經 task_pr.py 推分支→review→platform pr-merge.sh 合併→pr-land.sh 同步 main→push-remote.sh 推 main。
**派給誰:** swe-N（<TaskID> 由 lead 指派具體編號；本 triage 已裁決技術做法，swe-N 負責執行 Steps）
**不需修:** 否（push 主幹被擋，必須修復後才能出版）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/PUSH-FAIL-SENSITIVE-PATHS-triage.md
**預計驗證方式:** 
- 確認 `git -C /home/ubuntu/Workspace/oh-my-moda log --oneline -1 main` 不再包含 805b6bee 對 scripts/py/ 的變更，
- 確認 `push-remote.sh` 對 main 回傳 `PUSH OK`，
- 確認 task PR 已開且 platform 已合併到 main，
- 確認 `pr-land.sh` 已將 main 與 origin/main 同步，
