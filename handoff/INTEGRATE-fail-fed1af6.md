**Task ID:** INTEGRATE-fed1af6
**From:** integrate.sh（自動）
**To:** lead
**Background:** develop @ fed1af6 整合失敗：main 合入 develop 快照時衝突。main 未變動。包含的任務：SA-104
**Scope:** 由 lead 決定修法：派 swe 從 develop 開新分支修正後合入 develop（develop 有新 commit 後推進器自動重跑整合）。develop worktree 只接受 ff 合入，不在裡面 revert／reset。
**Evidence（/home/ubuntu/Workspace/oh-my-moda/docs/coordination/integrate-last.log 最後 40 行）：**
```
Auto-merging AGENTS.md
CONFLICT (content): Merge conflict in AGENTS.md
Auto-merging scripts/lib-roles.sh
CONFLICT (content): Merge conflict in scripts/lib-roles.sh
Automatic merge failed; fix conflicts and then commit the result.
```
**Notes:** 不要載入任何 skill；lead 不自己改程式碼（§8.3）；不用通知 coordinator。
