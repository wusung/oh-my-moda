**Task ID:** MAIN-CI-fail-e020de5f27f4
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #976 合入 main（merge commit e020de5f27f4d74929ae17891a231ff376514384）後，main push 的 CI 失敗，且相對合併前的基準（e020de5f27f4d74929ae17891a231ff376514384^1）是新失敗：
> CI NEWFAIL 1 d311_resume_id::resume_by_id_switches_session run=52514713227 base=52510944921
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha e020de5f27f4d74929ae17891a231ff376514384 --timeout 0 --baseline e020de5f27f4d74929ae17891a231ff376514384^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat e020de5f27f4d74929ae17891a231ff376514384` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply
