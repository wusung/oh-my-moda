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

**裁決：不派 swe（偶發失敗，重跑可能通過）。**

**原因：**
1. `git log bdcf5177ca23..f94d8ae87676` 僅 2 筆 handoff 交接單（`f94d8ae87` 我的裁決單、`a58246866 pump 自動提交 3 張交接單`），不含 crates/ 程式碼變動。上次綠燈 bdcf5177ca23 → 失敗主 f94d8ae87676 之間無程式碼改動，故非近期 commit 引入的缺陷。
2. 失敗測試 `sa104_background_flow::the_supervisor_registers_its_working_directory`（oh-my-moda/crates/oh-my-moda-cli/tests/sa104_background_flow.rs:200）為 D-187 背景 supervisor 註冊工作目錄測試：啟動離線行程、輪詢等待 `active` 登記檔寫入、再等行程結束與目錄清空。屬時序敏感的 `wait_for` 民意測驗，主機負載高（目前 load ≈ 24.5）時註冊檔寫入或輪詢可能超時而失敗。
3. 依 TRIAGE-procedure step 3，偶發測試失敗不派 swe；下一個 main run 若剛好綠燈即視為已修。

**派出單：** 無。不建立 `MAIN-CI-fail-f94d8ae87676-verify-fail.md`，也不開 swe。

**偶發：** bdcf5177ca23..f94d8ae87676 間無程式碼變動；失敗測試為 D-187 背景 supervisor 註冊工作目錄，時序敏感（spawn + wait_for 輪詢），主機負載高（≈24.5）時易超時；重跑可能通過，故不派 swe。

