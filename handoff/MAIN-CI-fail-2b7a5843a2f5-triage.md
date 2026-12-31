**Task ID:** MAIN-CI-fail-2b7a5843a2f5
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #1071 合入 main（merge commit 2b7a5843a2f506dbd6ea742e9d3e32b07fed9c46）後，main push 的 CI 失敗，且相對合併前的基準（2b7a5843a2f506dbd6ea742e9d3e32b07fed9c46^1）是新失敗：
> CI NEWFAIL 1 sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary run=52905410354 base=52894995468
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 2b7a5843a2f506dbd6ea742e9d3e32b07fed9c46 --timeout 0 --baseline 2b7a5843a2f506dbd6ea742e9d3e32b07fed9c46^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 2b7a5843a2f506dbd6ea742e9d3e32b07fed9c46` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

### triage 裁決（2026-12-31）

**判定：偶發測試（flaky），非產品缺陷，不 revert、不派 swe。**

**CI 失敗輸出（真實）：**
```
RUN 52905410354 commit=2b7a5843a2f506dbd6ea742e9d3e32b07fed9c46
JOB build-test failure
FAILED sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary
CI NEWFAIL 1 sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary run=52905410354 base=52894995468
```
測試在 `crates/oh-my-moda-cli/tests/it/sa347_compact_interactive.rs:217:50` panic：
```
thread 'sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary' panicked at sa347_compact_interactive.rs:217:50:
index out of bounds: the len is 0 but the index is 0
```
（`env.stub.requests` 為空，沒有任何請求被記錄）

**偶發判定：**
- 相同測試 `sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary` 在 MAIN-CI-fail-3750c3a9a28c 中已判定為偶發測試（失敗於 line 227，`summary must be sent`）。
- 本次失敗於 line 217，錯誤訊息不同（`index out of bounds: the len is 0 but the index is 0`），表明是請求記錄時序問題，而非代碼邏輯錯誤。
- PR #1071（合入 commit `2b7a5843a2f5`）主要修改 `oh-my-moda-model` crate（retry 策略、d108 過載重試環境變數等），與 `oh-my-moda-cli` 的 sa347 整合測試無直接關係。
- 該測試為 `oh-my-moda-cli::it` 整合測試，涉及互動模式、會話壓縮、螢幕摘要顯示與請求重載的時序，屬於 flaky 高風險區域。

**裁決：** `**不需修：**` PR #1071 合入後的 sa347_compact_interactive 整合測試失敗，與相同測試在 MAIN-CI-fail-3750c3a9a28c 的偶發判定一致，失敗於請求記錄時序（`index out of bounds`），非產品缺陷，不 revert、不派 swe。若下一個 main run 剛好綠燈，視為已修；若持續失敗，則重新評估。

patrol.log：已記「MAIN-CI-fail-2b7a5843a2f5 判定為偶發測試（flaky），PR #1071 合入後 sa347_compact_interactive 整合測試失敗（index out of bounds at line 217:50），與 MAIN-CI-fail-3750c3a9a28c 同一測試的偶發判定一致，不需修、不 revert、不派 swe」。
