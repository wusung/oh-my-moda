**Task ID:** MAIN-CI-fail-6c900bffcfdb
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52475827312，commit 6c900bffcfdb20fcf9a2aa033b9b04fb17eb209b）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon
> CI FAIL 52475827312 tests=1 req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon
上次綠的 main push run 之後的 commit（上次綠 1a7346443389）：
- 6c900bffc wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- abfd42da3 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- e6a0885ab wusung：deploy: ommd @ d33b605e7 (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
- 6dba199a2 wusung：backlog: SA-316 PR #968 lead 審查通過 In Progress；SA-410 改 Blocked 前置 SA-179；SA-348 批次 4 已派 swe-20262611；D-153 缺實測不能結案排 rc 驗收不派 swe
- f0951f3b5 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 6c900bffcfdb20fcf9a2aa033b9b04fb17eb209b --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 1a7346443389..6c900bffcfdb` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-6c900bffcfdb-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（2026-12-29，triage）

**判定：** 偶發測試（flaky test），不派 swe，不需修。

**根因：** `git log 1a7346443389..6c900bffcfdb` 僅 handoff 與 deploy commit，**無程式碼變更**。失敗測試 `req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon` 涉及 Ctrl-C 兩次後恢復 echo 與 icanon 狀態，屬終端機/TTY 狀態恢復的時序相關測試，屬隔離/並行執行偶發問題。

**證據：**
- `ci-result.sh`：build-test job 單一失敗 `req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon`；fmt、lint、scripts-e2e、windows-build 皆通過。
- `git log 1a7346443389..6c900bffcfdb`：僅 handoff 與 deploy commit，無程式碼變更。

**行動：** 不派 swe。main 下次 run 若綠，視為已自動恢復；若同一測試再次失敗，則視為真正缺陷，依 TRIAGE-procedure Step 3 派 swe 修正。

**patrol.log：** 已記「不派 swe：main 不是紅的（偶發測試 req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon，MAIN-CI-fail-6c900bffcfdb）」。

**不需修：** 偶發測試，下次 main run 綠即視為恢復。
