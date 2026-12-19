**Task ID:** MAIN-CI-fail-78fb153c319f
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50433943659，commit 78fb153c319f67c1fd64a775500a44637a107eb9）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> JOB windows-build failure
> FAILED ommd::commands::autocompact::tests::set_percent_writes_settings
> CI FAIL 50433943659 tests=1 ommd::commands::autocompact::tests::set_percent_writes_settings
上次綠的 main push run 之後的 commit（上次綠 f4ac6428a00a）：
- 78fb153c3 wusung：OMMD-WATCH: SA-132 閒置持續，版本相同，無新版，無待派
- e956ab308 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- 3f5bd5a00 wusung：OMMD-WATCH: SA-132 閒置持續，版本相同，無新版，無待派
- 1e7ac60e7 wusung：OMMD-WATCH: SA-132 閒置持續，版本相同，無新版，無待派
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 78fb153c319f67c1fd64a775500a44637a107eb9 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' f4ac6428a00a..78fb153c319f` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-78fb153c319f-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply
