**Task ID:** MAIN-CI-fail-7f61bcab4065
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50372261702，commit 7f61bcab406518050ac0010af1a4e1b6096483ca）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB windows-build failure
> JOB build-test failure
> FAILED instance::test_logs_instance_fake_herdr
> CI FAIL 50372261702 tests=1 instance::test_logs_instance_fake_herdr
上次綠的 main push run 之後的 commit（上次綠 eeaa75ff2b46）：
- 7f61bcab4 wusung：OMMD-WATCH: SA-132 空閒，版本相同，無新版、無待派，繼續監控
- c677147bf wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- e0bc5c260 wusung：Merge PR #352 merge eeaa75f into main（本機 main 同步，pr_merge.py）
- 376d3c51b wusung：SA-172: qa 補測，改寫 acceptance 腳本為真實黑箱測試並追加重驗段
- 4c91b4140 wusung：OMMD-WATCH: SA-132 空閒，版本相同，無新版、無待派，繼續監控
- b6c1b80a9 wusung：OMMD-WATCH: SA-132 閒置 894 分鐘，版本相同，無新版，backlog 無適合 swe-ommd Pending 任務，記錄無待派，繼續監控
- e9b3311a6 wusung：OMMD-WATCH: SA-132 空閒，版本相同，無新版、無待派，繼續監控
- b1c56399a wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 7f61bcab406518050ac0010af1a4e1b6096483ca --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' eeaa75ff2b46..7f61bcab4065` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-7f61bcab4065-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**判定：** MAIN-CI-fail 7f61bcab4065，main push run 50372261702（commit 7f61bcab4065）**CI FAIL**，真實程式碼回歸，需修正。

**CI 狀態（Evidence，來自 ci-result.sh 真實輸出）：**
- changes success, windows-build failure（非阻塞），lint success, build-test **failure**, deps success, fmt success, scripts-e2e success, release-bin skipped
- **FAILED instance::test_logs_instance_fake_herdr**
- **CI FAIL 50372261702 tests=1 instance::test_logs_instance_fake_herdr**

**肇事 commit 與角色（`git log eeaa75ff2b46..7f61bcab4065`）：**
- 7f61bcab4 wusung：OMMD-WATCH: SA-132 空閒，版本相同，無新版、無待派，繼續監控
- c677147bf wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- e0bc5c260 wusung：Merge PR #352 merge eeaa75f into main（本機 main 同步，pr_merge.py）→ 含 `handoff/FIX-instance-test-race-merge-platform.md`（instance 測試競態修正，可能不完整）
- 376d3c51b wusung：SA-172: qa 補測，改寫 acceptance 腳本為真實黑箱測試並追加重驗段（僅 acceptance 檔案，不涉及 instance 測試）
- 4c91b4140 / b6c1b80a9 / e9b3311a6 wusung：OMMD-WATCH 監控提交
- b1c56399a wusung：handoff: 自動提交 5 張交接單（pump 規則 11）

失敗測試 `instance::test_logs_instance_fake_herdr` 位於 `oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs`，由 D-004 引入，D-004 fix commit `629c66510` 已是 main 及 7f61bcab4065 祖先。CI 上該測試失敗，疑似 fake herdr `agent read` 處理或 `logs_instance` 實作在並行/CI 環境下仍有競態或路徑解析問題。

**裁決：** **修正（不 revert）。** 寫 `handoff/MAIN-CI-fail-7f61bcab4065-verify-fail.md`（分類：實作缺陷），推進器規則 10 以 `swe-fix-start.sh` 從 origin/main 開 swe 修正 `instance.rs` / `tests/instance.rs` 中的 fake herdr 競態或 `logs_instance` 實作問題。修正後以 `task_pr.py open` 開 task PR 走一般批次合入 main。

**派發單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-7f61bcab4065-verify-fail.md`（需由推進器以 swe-fix-start.sh 建立，或由 triage 直接建立並推進器接手）。
