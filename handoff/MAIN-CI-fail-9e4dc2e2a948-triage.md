**Task ID:** MAIN-CI-fail-9e4dc2e2a948
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #1038 合入 main（merge commit 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5）後，main push 的 CI 失敗，且相對合併前的基準（9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5^1）是新失敗：
> CI NEWFAIL 1 d145_env_background::respawn_reapplies_the_current_settings run=52730194750 base=52720040774
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5 --timeout 0 --baseline 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 9e4dc2e2a9487e8e1f0c1442407ef0beae64e0f5` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply
