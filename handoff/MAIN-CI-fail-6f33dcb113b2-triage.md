**Task ID:** MAIN-CI-fail-6f33dcb113b2
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #627 合入 main（merge commit 6f33dcb113b2dbc7fdffce7471e9eb017244366b）後，main push 的 CI 失敗，且相對合併前的基準（6f33dcb113b2dbc7fdffce7471e9eb017244366b^1）是新失敗：
> CI FAIL 51139980156 job=lint
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 6f33dcb113b2dbc7fdffce7471e9eb017244366b --timeout 0 --baseline 6f33dcb113b2dbc7fdffce7471e9eb017244366b^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 6f33dcb113b2dbc7fdffce7471e9eb017244366b` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**triage 裁決（2026-12-23）：修正，不 revert；沿用既有的同一失敗，不另派。** 修正單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md（swe-20262257 執行中）

- **Step 1：** `CI FAIL 51139980156 job=lint`；build-test、scripts-e2e、fmt、deps、windows-build 皆 success。
- **log：** `VIOLATION file …/loop_.rs 1169 > 基準 1166`、`MODULE-LINT FAIL 1`，只有這一項違規。
- **與 PR #627 無關：** 超標由 PR #605 帶入（1170 行）；#627 反而少 1 行，成為 1169 行。
- **單上「相對基準是新失敗」不成立：** 合併前的 main 已有同一項 lint 失敗，見 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-triage.md
- **結案條件：** 修正合入後，main 的 push run lint 為 success，本單同時結案。

**結案：**（triage 2026-12-23 04:03）PR #649 合入 main（31c96b9da），`CI PASS 51153845626`，lint success。
