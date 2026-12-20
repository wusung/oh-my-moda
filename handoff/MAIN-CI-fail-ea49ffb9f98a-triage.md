**Task ID:** MAIN-CI-fail-ea49ffb9f98a
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #475 合入 main（merge commit ea49ffb9f98ab8ad49c8d917ec3081a91a294543）後，main push 的 CI 失敗，且相對合併前的基準（ea49ffb9f98ab8ad49c8d917ec3081a91a294543^1）是新失敗：
> CI FAIL 50605635429 job=scripts-e2e
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha ea49ffb9f98ab8ad49c8d917ec3081a91a294543 --timeout 0 --baseline ea49ffb9f98ab8ad49c8d917ec3081a91a294543^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat ea49ffb9f98ab8ad49c8d917ec3081a91a294543` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply
