**Task ID:** MAIN-CI-fail-4fd9927e7bb1
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #374 合入 main（merge commit 4fd9927e7bb14d8234b04ecbded2cc446284e0bc）後，main push 的 CI 失敗，且相對合併前的基準（4fd9927e7bb14d8234b04ecbded2cc446284e0bc^1）是新失敗：
> CI NEWFAIL 1 ommd::commands::autocompact::tests::show_window_default_when_no_settings run=50448658590 base=50446896755
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 4fd9927e7bb14d8234b04ecbded2cc446284e0bc --timeout 0 --baseline 4fd9927e7bb14d8234b04ecbded2cc446284e0bc^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 4fd9927e7bb14d8234b04ecbded2cc446284e0bc` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**判定：** CI NEWFAIL（build-test failure），分類為實作缺陷，須修正（不 revert）。失敗測試 `ommd::commands::autocompact::tests::show_window_default_when_no_settings` 與 MAIN-CI-fail-408b7df52996、b23b501f7ba8 相同（autocompact 測試 temp file 平行碰撞）。PR #374 合入 main 後，相對基準 run 50446896755（綠）出現新失敗。

**CI 結果（ci-result.sh 真實輸出）：**
```
RUN 50448658590 commit=4fd9927e7bb14d8234b04ecbded2cc446284e0bc
JOB changes success
JOB deps success
JOB windows-build failure
JOB scripts-e2e success
JOB fmt success
JOB lint success
JOB build-test failure
JOB release-bin skipped
FAILED ommd::commands::autocompact::tests::show_window_default_when_no_settings
BASE 50446896755 failed=0
CI NEWFAIL 1 ommd::commands::autocompact::tests::show_window_default_when_no_settings run=50448658590 base=50446896755
```

**合入內容（`git show --stat 4fd9927e7bb14d8234b04ecbded2cc446284e0bc`）：**
```
Merge pull request #374 from wusung/SA-095-swe-20261807
[SA-095] SA-095 /copy [N] 剪貼簿斜線命令（REQ-095）
 oh-my-moda/crates/oh-my-moda-agent/src/agent.rs    |   2 +-
 .../crates/oh-my-moda-agent/src/copy_command.rs    | 293 +++++++++++++++++++++
 .../crates/oh-my-moda-agent/src/copy_command/tests.rs     | 132 ++++++++++
 oh-my-moda/crates/oh-my-moda-agent/src/lib.rs      |   1 +
 .../crates/oh-my-moda-agent/src/slash_commands.rs  |   6 +-
 5 files changed, 432 insertions(+), 2 deletions(-)
```
PR #374 改的是 copy_command 相關檔案，不涉及 autocompact；但合併後 autocompact 測試失敗，說明 autocompact 測試 temp file 平行碰撞問題被新的測試並行模式觸發。

**派出的修正單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-4fd9927e7bb1-verify-fail.md`

**派出的 swe：** `swe-20261810`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-4fd9927e7bb1-swe-20261810`（已由 swe-fix-start.sh 從 origin/main 新開，分支 `MAIN-CI-fail-4fd9927e7bb1-swe-20261810`）

**修正步驟（swe-20261810 執行）：**
1. Read `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-4fd9927e7bb1-verify-fail.md`，找出失敗項目與建議修正點
2. 修正 `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 的 `test_path()`，加入單調遞增序號（`ommd-autocompact-test-{threadId}-{n}.json`），與 main 上 SA-100（042fec1d7）及之前兩次修正相同做法
3. 在 worktree 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過後 commit
4. 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-4fd9927e7bb1 --body-file -` 重推 PR，重新 review
5. 只修本任務的問題；不合併、不直接執行 gh、不 prompt platform
