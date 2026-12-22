**Task ID:** MAIN-CI-fail-7beca136c054
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #587 合入 main（merge commit 7beca136c0547832cb8a50bbdc4133e5e16e42ba）後，main push 的 CI 失敗，且相對合併前的基準（7beca136c0547832cb8a50bbdc4133e5e16e42ba^1）是新失敗：
> CI NEWFAIL 2 sa012_output_format::sa012_json_error_unreachable_endpoint,sa012_output_format::sa012_stdin_prompt_when_no_positional run=50942750325 base=50929599009
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 7beca136c0547832cb8a50bbdc4133e5e16e42ba --timeout 0 --baseline 7beca136c0547832cb8a50bbdc4133e5e16e42ba^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 7beca136c0547832cb8a50bbdc4133e5e16e42ba` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply
