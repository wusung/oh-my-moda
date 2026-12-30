**Task ID:** MAIN-CI-fail-4aadcbe50569
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52685381722，commit 4aadcbe505691dba22f8d2b8b87ba6ff8d2d985e）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d202_pre_tool_context::long_and_unsafe_contexts
> CI FAIL 52685381722 tests=1 d202_pre_tool_context::long_and_unsafe_contexts
上次綠的 main push run 之後的 commit（上次綠 b0b5b064b865）：
- 4aadcbe50 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 14b7266f9 wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- 4b3ce68e5 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- 9e1d8dad0 wusung：SA-365: 需求釐清（PM）
- 3261a303c wusung：backlog: SA-182 第 2 批派工，SA-365 PR #1033 暫緩合併註記
- b81045310 wusung：handoff: 自動提交 7 張交接單（pump 規則 11）
- 9dfd4be4d wusung：backlog: D-330 PR #1031 lead 審查通過，CI 執行中
- 7cbb4bd03 wusung：deploy: ommd @ 74b6894ce (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 4aadcbe505691dba22f8d2b8b87ba6ff8d2d985e --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' b0b5b064b865..4aadcbe50569` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-4aadcbe50569-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply
