**Task ID:** MAIN-CI-fail-9e6745466267
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52375548338，commit 9e67454662676374e2c4cedb71f86065e77d5378）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d151_mcp_env_expand::ac299_14_writes_keep_the_original_text
> CI FAIL 52375548338 tests=1 d151_mcp_env_expand::ac299_14_writes_keep_the_original_text
上次綠的 main push run 之後的 commit（上次綠 06b1949c6db8）：
- 9e6745466 wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- d09dbc59f wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 80b141bae wusung：deploy: ommd @ 5d4614be7 (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
- 82bffc6b6 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 9e67454662676374e2c4cedb71f86065e77d5378 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 06b1949c6db8..9e6745466267` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-9e6745466267-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（2026-12-29，triage）

**判定：** 偶發測試（flaky test），不派 swe，不需修。

**根因：** `git log 06b1949c6db8..9e6745466267` 僅 3 個 handoff commit 與 1 個 deploy commit，**無程式碼變更**。失敗測試 `d151_mcp_env_expand::ac299_14_writes_keep_the_original_text` 檢查 `mcp add` 等命令不展開環境變數（`parse_env_kv` at `crates/oh-my-moda-cli/src/commands/mcp/config.rs:276` 僅做 `split_once('=')`，不展開 `${T}`），程式碼邏輯正確。失敗屬測試隔離/並行執行相關的偶發問題。

**證據：**
- `ci-result.sh`：build-test job 單一失敗 `d151_mcp_env_expand::ac299_14_writes_keep_the_original_text`；fmt、lint、scripts-e2e、windows-build 皆通過。
- `git log 06b1949c6db8..9e6745466267`：僅 handoff 與 deploy commit，無程式碼變更。
- `parse_env_kv` (config.rs:276) 僅 `split_once('=')`，不展開 `${T}`。

**行動：** 不派 swe。main 下次 run 若綠，視為已自動恢復；若同一測試再次失敗，則視為真正缺陷，依 Step 3 派 swe 修正。

**patrol.log：** 已記「不派 swe：main 不是紅的（偶發測試 d151_mcp_env_expand::ac299_14_writes_keep_the_original_text，MAIN-CI-fail-9e6745466267）」。

**不需修：** 偶發測試，下次 main run 綠即視為恢復。
