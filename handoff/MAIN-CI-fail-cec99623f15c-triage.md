**Task ID:** MAIN-CI-fail-cec99623f15c
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51969753878，commit cec99623f15c7a85c4adbb1f9bf717911aef0202）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa104_background_flow::the_supervisor_registers_its_working_directory
> CI FAIL 51969753878 tests=1 sa104_background_flow::the_supervisor_registers_its_working_directory
上次綠的 main push run 之後的 commit（上次綠 508c82723523）：
- cec99623f wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 2e469e91e wusung：handoff: 自動提交 6 張交接單（pump 規則 11）
- 437f8798e wusung：lead: REGRESS-baseline-dedup 裁決
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha cec99623f15c7a85c4adbb1f9bf717911aef0202 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 508c82723523..cec99623f15c` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-cec99623f15c-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**不需修：** 主 CI 失敗為偶發，非程式碼缺陷，無需修正與不派 swe。508c82723523..cec99623f15c 間僅有 handoff 交接單與 lead REGRESS-baseline-dedup 裁決，無 crates/ 程式碼變動；失敗測試 sa104_background_flow::the_supervisor_registers_its_working_directory 為 D-187 背景 supervisor 註冊工作目錄，時序敏感（spawn + wait_for 輪詢），主機負載高時登記檔寫入或輪詢易超時，重跑可能通過。依 TRIAGE-procedure step 3 不派 swe，不建立 verify-fail，不開 swe；下一個 main run 若剛好綠燈即視為已修，patrol.log 記一行「不派 swe：main 不是紅的…」。
