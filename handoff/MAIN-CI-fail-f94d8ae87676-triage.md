**Task ID:** MAIN-CI-fail-f94d8ae87676
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51950033087，commit f94d8ae876765b76fbfa42d419216b5b42ad5f75）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa104_background_flow::the_supervisor_registers_its_working_directory
> CI FAIL 51950033087 tests=1 sa104_background_flow::the_supervisor_registers_its_working_directory
上次綠的 main push run 之後的 commit（上次綠 bdcf5177ca23）：
- f94d8ae87 wusung：handoff: MAIN-CI-fail-005b95c8a95b 裁決為偶發失敗，不派 swe
- a58246866 wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha f94d8ae876765b76fbfa42d419216b5b42ad5f75 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' bdcf5177ca23..f94d8ae87676` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-f94d8ae87676-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**不需修（由既有分支處理）：** main CI 失敗為產品競爭條件，非主機負載偶發：背景會話登記目錄時，父行程正在刪空目錄，`create_dir_all` 回 `File exists` 後沒有重試，會話就沒有登記（`the_supervisor_registers_its_working_directory`）。用戶 chat 2026-12-27 已找到根因並修，分支 `FLAKY-supervisor-registers-swe-20262498` 已在處理，請不要另派。bdcf5177ca23..f94d8ae87676 間無 crates/ 程式碼變動。不建立 verify-fail，不開 swe；等 `FLAKY-supervisor-registers-swe-20262498` 合入後主 CI 恢復。

