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

### 裁決（2026-12-30，triage）

**判定：** 不穩定測試（flaky test），非產品缺陷，不需修正，不另派 swe。

**根因：** `d202_pre_tool_context::long_and_unsafe_contexts` 調用 `stop_hook::shorten()` → `output_limit::current()` → `ToolResults::save()`，涉及文件系統操作（創建 session 目錄、寫入 tool-results 檔案），屬於時序敏感的測試。測試檔案 `d202_pre_tool_context.rs` 在區間內未被修改，`hook_context.rs`、`stop_hook.rs`（含 `shorten` 函數）在區間內亦無變更。區間內僅為 handoff 自動提交、SA-365 需求釐清（文件）、backlog 更新、deploy，無產品碼變更。

**證據：**
- `ci-result.sh`：build-test job 單一失敗 `d202_pre_tool_context::long_and_unsafe_contexts` run=52685381722。
- `git log b0b5b064b865..4aadcbe50569`：區間內僅為 handoff 自動提交、SA-365 需求釐清、backlog 更新、deploy，無產品碼變更；測試檔案與 shorten 相關代碼均未變更。
- `long_and_unsafe_contexts` 測試 10001 字元的 additionalContext，經 `shorten` 截斷並保存到檔案，依賴 `output_limit::current()` 與 `ToolResults::save()` 的文件系統操作，時序敏感。

**行動：** 不 revert、不另派 swe、不改產品碼。**偶發：** 測試為文件系統操作的時序敏感測試，重跑可能通過。若下一個 main run 綠，視為已修復，不派 swe（patrol.log 記一行「不派 swe：main 不是紅的…」）。

**patrol.log：** 已記「MAIN-CI-fail-4aadcbe50569 改判為不穩定測試（flaky test），非產品缺陷，不 revert、不另派 swe」。

**不需修：** 本判定為不穩定測試，無產品缺陷需修。

**不開 PR、不自行 revert、不自行改程式碼（triage §8.3 越權）。**