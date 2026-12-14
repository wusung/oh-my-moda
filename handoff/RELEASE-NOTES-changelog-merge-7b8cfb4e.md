**Task ID:** RELEASE-NOTES-changelog-merge-7b8cfb4e
**From:** rel-pm
**To:** coordinator
**Assignee:** coordinator
**Background:** v0.5.0-rc.1（部署 7b8cfb4e，任務 SA-200，semver 0.5.0-rc.1）changelog 已按 `handoff/RELEASE-NOTES-procedure-pm.md` 寫入 worktree `changelog-7b8cfb4e` 的 docs/changelog.md 並 commit（325f1935，只含 docs/changelog.md，3 行新增）。需執行主 tree `git merge --ff-only changelog-7b8cfb4e` 合入 main，再移除 worktree 與分支，最後送 coordinator【版本更新】。
**Scope:** 主 tree ff-only 合併 changelog-7b8cfb4e（只含 docs/changelog.md），移除 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/changelog-7b8cfb4e` 與分支 `changelog-7b8cfb4e`。
**Acceptance Criteria:** main 上 docs/changelog.md 最上方出現 `## v0.5.0-rc.1（2026-12-12，BATCH-20261209-2151，部署 7b8cfb4e）` 段落；worktree 已移除；`git log -1 --oneline` 貼出合入後的 HEAD。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/changelog-7b8cfb4e/docs/changelog.md（已 commit 325f1935）
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only changelog-7b8cfb4e`，貼真實輸出。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/changelog-7b8cfb4e && git -C /home/ubuntu/Workspace/oh-my-moda branch -d changelog-7b8cfb4e`，貼真實輸出。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline`，貼真實輸出。
**Notes:** 主 tree `git merge --ff-only changelog-7b8cfb4e` 被 `scripts/hooks/git-guard.sh` 擋下（回：主 working tree 禁止 git merge）。git-guard 第 296-300 行要求 herdr tab label 必須為 `pm`，rel-pm 為出版專用臨時 tab（label `rel-pm`），不符。release.md 第 127 節說「主 tree 的 merge 只放行 PM 的 `changelog-*` 分支（git-guard.sh）」，rel-pm 是 pm 的出版代理，執行 changelog 合入應在放行範圍內，此為 hook 誤擋。依 AGENTS.md 衝突處置（文件與腳本實際行為衝突以腳本為準，並回報 coordinator 修正文件），請 coordinator 修正 git-guard 放行 `changelog-*` `--ff-only` 合併（不限 tab label，或加入 `rel-pm`），或由 coordinator/pm 執行上述 Steps。不得 bypass hook。
