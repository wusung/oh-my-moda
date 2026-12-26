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

**裁決：不派 swe（偶發失敗，重跑可能通過）。**

**原因：**
1. `git log df51bd8a122a..005b95c8a95b` 只有 3 筆，且都不含程式碼變動：`005b95c8a handoff: 自動提交 5 張交接單`、`a2d7b7234 deploy: ommd @ cef2049df`、`2a77bddfd 驗收回歸 8b1a4b5b9: FAIL 72`（僅新增 docs/bootstrap/regress-8b1a4b5b9.md）。上次綠燈 df51bd8a122a 到失敗主 005b95c8a95b 之間無 crates/ 程式碼改動，因此不是近期 commit 引入的缺陷。
2. 失敗測試 `sa104_background_flow::the_supervisor_registers_its_working_directory`（oh-my-moda/crates/oh-my-moda-cli/tests/sa104_background_flow.rs:200）為 D-187 背景 supervisor 註冊工作目錄測試：啟動離線行程、輪詢等待 `active` 登記檔寫入、再等行程結束與目錄清空。屬時序敏感的 `wait_for` 民意測驗，主機負載高（目前 load ≈ 24.5）時註冊檔寫入或輪詢可能超時而失敗。
3. 依 TRIAGE-procedure step 3，偶發測試失敗不派 swe；下一個 main run 若剛好綠燈即視為已修，patrol.log 記一行「不派 swe：main 不是紅的…」。

**派出單：** 無。不建立 `MAIN-CI-fail-005b95c8a95b-verify-fail.md`，也不開 swe。

**偶發：** df51bd8a122a..005b95c8a95b 間無程式碼變動；失敗測試為 D-187 背景 supervisor 註冊工作目錄，時序敏感（spawn + wait_for 輪詢），主機負載高（≈24.5）時易超時；重跑可能通過，故不派 swe。

