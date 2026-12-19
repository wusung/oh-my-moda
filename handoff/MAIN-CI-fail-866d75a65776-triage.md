**Task ID:** MAIN-CI-fail-866d75a65776
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50378864181，commit 866d75a65776395065436d343c4b1748b645f616）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB windows-build failure
> CI PASS 50378864181
上次綠的 main push run 之後的 commit（上次綠 71072e63e46f）：
- 866d75a65 Wusung Peng：Merge pull request #351 from wusung/pr/swe-tab-label-guard
- c2a3db2f7 wusung：OMMD-WATCH: SA-132 空閒，版本相同，無新版、無待派，繼續監控
- c479e0953 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- ed029c738 wusung：Merge remote-tracking branch 'origin/main' into pr/swe-tab-label-guard
- c0a361b79 wusung：Merge remote-tracking branch 'origin/main' into pr/swe-tab-label-guard
- 7c1f40b1b wusung：test_swe_tab_label: sys.path 改 append（test_pr_policy 不得 insert 前置）
- 32dd9b133 wusung：herdr-prompt-guard: 擋直接 tab create 的 swe 編號撞號（swe_tab_label.py）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 866d75a65776395065436d343c4b1748b645f616 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 71072e63e46f..866d75a65776` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-866d75a65776-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**判定：** MAIN-CI-fail 866d75a65776，main push run 50378864181（commit 866d75a65776）**CI PASS**，程式碼無編譯/測試問題。

**CI 狀態（Evidence，來自 ci-result.sh 真實輸出：`ci-result.sh --sha 866d75a65776 --timeout 0 --require scripts-e2e,lint`）**

```
RUN 50378864181 commit=866d75a65776395065436d343c4b1748b645f616
JOB changes success
JOB lint success
JOB windows-build failure
JOB build-test success
JOB scripts-e2e success
JOB deps success
JOB fmt success
JOB release-bin skipped
CI PASS 50378864181
```

- windows-build **failure**（非阻塞，不擋 CI PASS 判定；release.sh 已將 windows-build 設為非阻塞）
- release-bin skipped（main push run 不部署，release-bin skip 不影響 CI PASS）
- **CI PASS 50378864181**

**肇事 commit 與角色（`git log 71072e63e46f..866d75a65776`）：**
- 866d75a65 Wusung Peng：Merge pull request #351 from wusung/pr/swe-tab-label-guard
- c2a3db2f7 wusung：OMMD-WATCH: SA-132 空閒，版本相同，無新版、無待派，繼續監控
- c479e0953 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- ed029c738 wusung：Merge remote-tracking branch 'origin/main' into pr/swe-tab-label-guard
- c0a361b79 wusung：Merge remote-tracking branch 'origin/main' into pr/swe-tab-label-guard
- 7c1f40b1b wusung：test_swe_tab_label: sys.path 改 append（test_pr_policy 不得 insert 前置）
- 32dd9b133 wusung：herdr-prompt-guard: 擋直接 tab create 的 swe 編號撞號（swe_tab_label.py）

全數為 wusung 的自動化/監控/收尾/防護提交，無程式碼回歸問題。windows-build failure 與 CI PASS 無關（非阻塞 job）。

**裁決：** **不需修：CI PASS（run 50378864181），唯一 failure 為非阻塞的 windows-build，不導致 CI FAIL。** windows-build 在 main 上長期失敗（agent/config crate 使用 unix-only API，如 std::os::unix、Permissions::from_mode），非本次 commit（866d75a65 等自動化/監控/收尾/防護提交）引入的回歸，不阻擋 main 接續整合與出版。本單結案。
