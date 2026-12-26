**Task ID:** MAIN-CI-fail-005b95c8a95b
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51946537293，commit 005b95c8a95b14f7281e06bc5118880c29f66f40）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa104_background_flow::the_supervisor_registers_its_working_directory
> CI FAIL 51946537293 tests=1 sa104_background_flow::the_supervisor_registers_its_working_directory
上次綠的 main push run 之後的 commit（上次綠 df51bd8a122a）：
- 005b95c8a wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- a2d7b7234 wusung：deploy: ommd @ cef2049df (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
- 2a77bddfd wusung：驗收回歸 8b1a4b5b9: FAIL 72
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 005b95c8a95b14f7281e06bc5118880c29f66f40 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' df51bd8a122a..005b95c8a95b` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-005b95c8a95b-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**不需修（由既有分支處理）：** main CI 失敗為產品競爭條件，非主機負載偶發：背景會話登記目錄時，父行程正在刪空目錄，`create_dir_all` 回 `File exists` 後沒有重試，會話就沒有登記（`the_supervisor_registers_its_working_directory`）。用戶 chat 2026-12-27 已找到根因並修，分支 `FLAKY-supervisor-registers-swe-20262498` 已在處理，請不要另派。df51bd8a122a..005b95c8a95b 間無 crates/ 程式碼變動。不建立 verify-fail，不開 swe；等 `FLAKY-supervisor-registers-swe-20262498` 合入後主 CI 恢復。

