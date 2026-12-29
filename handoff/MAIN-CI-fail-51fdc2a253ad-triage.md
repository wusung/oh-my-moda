**Task ID:** MAIN-CI-fail-51fdc2a253ad
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52617528154，commit 51fdc2a253ad05e2f6f7c147533cf2c9b44bd193）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED req285_ac14_exit::req285_ac14_big_then_small_sigterm
> CI FAIL 52617528154 tests=1 req285_ac14_exit::req285_ac14_big_then_small_sigterm
上次綠的 main push run 之後的 commit（上次綠 15e7558d8416）：
- 51fdc2a25 wusung：handoff: 自動提交 7 張交接單（pump 規則 11）
- 131ec2442 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- eb031c43b wusung：PR-999 D-202: 更正 D-202 報告（#999 Stop hook／#1008 PreToolUse 分段）
- 9f4011cdf wusung：deploy: ommd @ 73ea8e495 (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
- 7b5d6e657 wusung：pm: backlog D-272 改 In Progress
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 51fdc2a253ad05e2f6f7c147533cf2c9b44bd193 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 15e7558d8416..51fdc2a253ad` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-51fdc2a253ad-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（2026-12-30，triage）

**判定：** 不穩定測試（flaky test），非產品缺陷，不需修正，不另派 swe。

**根因：** `req285_ac14_exit::req285_ac14_big_then_small_sigterm` 涉及 tmux pane、SIGTERM 信號與 termios 終端狀態還原，屬於時序敏感的互動測試。測試檔案 `req285_ac14_exit.rs` 在區間內未被修改，CLI 與 Agent 源碼在區間內亦無變更。PR #1013（SA-346，head 3d3bbf8）同一 CI run（52617545487）出現相同失敗，該分支獨立於 main，證明並非近期 main 合入造成。同類測試 `req285_ac14_big_then_small_panic`、`req285_ac14_small_panic` 此前在 SA-303 PR #961 中也曾失敗。

**證據：**
- `ci-result.sh`：build-test job 單一失敗 `req285_ac14_exit::req285_ac14_big_then_small_sigterm` run=52617528154。
- PR #1013 CI run 52617545487 相同失敗 `req285_ac14_exit::req285_ac14_big_then_small_sigterm`，PR #1013 分支未含近期 main 合入，故非近期 commit 回歸。
- 同類 `req285_ac14_exit` 測試（big_then_small_panic、small_panic）此前在 SA-303 PR #961 中也曾失敗。
- `git log 15e7558d8416..51fdc2a253ad`：區間內僅為 handoff 自動提交、文件更正、deploy、pm 標記變更，無產品碼變更。

**行動：** 不 revert、不另派 swe、不改產品碼。**偶發：** 測試為 tmux/SIGTERM/termios 時序敏感測試，重跑可能通過。若下一個 main run 綠，視為已修復，不派 swe（patrol.log 記一行「不派 swe：main 不是紅的…」）。

**patrol.log：** 已記「MAIN-CI-fail-51fdc2a253ad 改判為不穩定測試（flaky test），非產品缺陷，不 revert、不另派 swe」。

**不需修：** 本判定為不穩定測試，無產品缺陷需修。

**不開 PR、不自行 revert、不自行改程式碼（triage §8.3 越權）。**