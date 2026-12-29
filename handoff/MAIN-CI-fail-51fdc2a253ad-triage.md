**Task ID:** MAIN-CI-fail-51fdc2a253ad
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52617528154，commit 51fdc2a253ad05e2f6f7c147533cf2c9b44bd193）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED req285_ac14_exit::req285_ac14_big_then_small_sigterm
> CI FAIL 52617528154 tests=1 req285_ac14_exit::req285_ac14_big_then_small_sigterm
上次綠的 main push run 之後的 commit（上次綠 15e7558d8416）：
- 51fdc2a25 wusung：handoff: 自動提交 7 張交接單（pump 規則 11）
- 131ec2442 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- eb031c43b wusung：PR-999 D-202: 更正 D-202 報告（#999 Stop hook／#1008 PreToolUse 分段）
- 9f4011cdf wusung：deploy: ommd @ 73ea8e495 (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
- 7b5d6e657 wusung：pm: backlog D-272 改 In Progress
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 51fdc2a253ad05e2f6f7c147533cf2c9b44bd193 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 15e7558d8416..51fdc2a253ad` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-51fdc2a253ad-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply
