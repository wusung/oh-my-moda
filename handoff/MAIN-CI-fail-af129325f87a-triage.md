**Task ID:** MAIN-CI-fail-af129325f87a
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52006853878，commit af129325f87a52c19fa98fab10aadd52e8e714a4）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d198_queue_edges::shrinking_below_the_threshold_keeps_everything
> CI FAIL 52006853878 tests=1 d198_queue_edges::shrinking_below_the_threshold_keeps_everything
上次綠的 main push run 之後的 commit（上次綠 40409796c318）：
- af129325f wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- 10ecbe92e wusung：D-157: 狀態 Pending 改為 In Progress，swe-ommd 接手（PM）
- c0d5e1f66 wusung：handoff: 自動提交 8 張交接單（pump 規則 11）
- 1a39b9aaf wusung：triage: 4 張 supervisor-registers CI fail 票 Reply 標頭改為精確 **不需修：** 格式
- 1caae319f wusung：handoff: 自動提交 1 張交接單（pump 規則 11）
- 18adc681d wusung：triage: OMMD-WATCH todowrite create D-302 缺陷已修正
- 691f57d92 wusung：deploy: ommd @ 0d439bc9d (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha af129325f87a52c19fa98fab10aadd52e8e714a4 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 40409796c318..af129325f87a` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-af129325f87a-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply
