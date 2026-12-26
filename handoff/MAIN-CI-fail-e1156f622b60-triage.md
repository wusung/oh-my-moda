**Task ID:** MAIN-CI-fail-e1156f622b60
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51988601857，commit e1156f622b60b41e7561494a6a943dd3951af109）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d226_sandbox_links::repeated_swaps_never_reach_another_session
> CI FAIL 51988601857 tests=1 d226_sandbox_links::repeated_swaps_never_reach_another_session
上次綠的 main push run 之後的 commit（上次綠 049564a6a08e）：
- e1156f622 wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- 9c9e83f12 wusung：D-194: 改為 Deployed，已由 D-220（#844）併入，不擋 SA-365（PM）
- c867c081e wusung：驗收實測 D-234: PASS（qa）
- d80b430ba wusung：驗收實測 D-233: PASS（qa）
- 8c3538e9e wusung：驗收實測 D-231: PASS（qa）
- 95bfd463b wusung：D-061: 狀態 Pending 改為 In Progress，swe-ommd 接任（PM）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha e1156f622b60b41e7561494a6a943dd3951af109 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 049564a6a08e..e1156f622b60` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-e1156f622b60-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply
