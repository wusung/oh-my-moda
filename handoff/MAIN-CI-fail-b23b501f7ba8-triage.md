**Task ID:** MAIN-CI-fail-b23b501f7ba8
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #370 合入 main（merge commit b23b501f7ba82229486bfa8e6857c599b16c5a2c）後，main push 的 CI 失敗，且相對合併前的基準（b23b501f7ba82229486bfa8e6857c599b16c5a2c^1）是新失敗：
> CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50442964137 base=50442174430
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha b23b501f7ba82229486bfa8e6857c599b16c5a2c --timeout 0 --baseline b23b501f7ba82229486bfa8e6857c599b16c5a2c^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat b23b501f7ba82229486bfa8e6857c599b16c5a2c` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**判定：** CI NEWFAIL（build-test failure），分類為實作缺陷，須修正（不 revert）。失敗測試 `ommd::commands::autocompact::tests::set_percent_writes_settings` 與 MAIN-CI-fail-78fb153c319f、MAIN-CI-fail-408b7df52996 相同（autocompact 設定讀寫鍵名不一致）。PR #370 合入 main 後，相對基準 run 50442174430（綠）出現新失敗。

**CI 結果（ci-result.sh 真實輸出）：**
```
RUN 50442964137 commit=b23b501f7ba82229486bfa8e6857c599b16c5a2c
JOB changes success
JOB lint success
JOB build-test failure
JOB scripts-e2e success
JOB windows-build failure
JOB deps success
JOB fmt success
JOB release-bin skipped
FAILED ommd::commands::autocompact::tests::set_percent_writes_settings
BASE 50442174430 failed=0
CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50442964137 base=50442174430
```

**合入內容（`git show --stat b23b501f7ba82229486bfa8e6857c599b16c5a2c`）：**
```
Merge pull request #370 from wusung/SA-100-swe-20261798
[SA-100] SA-100 實作 /usage /cost /stats 用量與花費斜線命令（REQ-081）
 docs/notes/swe/SA-100.md                           |  9 +++++++++
 .../src/commands/autocompact/tests.rs              |  8 +++++++-
 .../crates/oh-my-moda-cli/src/commands/dispatch.rs |  2 +-
 .../crates/oh-my-moda-cli/src/commands/usage.rs    | 22 +++++++++++++++++-----
 .../oh-my-moda-cli/src/commands/usage/tests.rs     | 19 +++++++++++++++++++
 5 files changed, 53 insertions(+), 7 deletions(-)
```
PR #370 修改了 `autocompact/tests.rs`，將測試預置鍵從 `autoCompactWindow` 改為 `autocompact`，與實作不一致，導致測試失敗。

**派出的修正單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b23b501f7ba8-verify-fail.md`

**派出的 swe：** `swe-20261805`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b23b501f7ba8-swe-20261805`（已由 swe-fix-start.sh 從 origin/main 新開，分支 `MAIN-CI-fail-b23b501f7ba8-swe-20261805`）

**修正步驟（swe-20261805 執行）：**
1. Read `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b23b501f7ba8-verify-fail.md`，找出失敗項目與建議修正點
2. 修正 `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 的 `set_percent_writes_settings` 測試，將預置鍵 `autocompact` 改回 `autoCompactWindow`，與實作 `set_window`（`autocompact.rs`）及 `oh-my-moda-config` `SETTINGS_KEY = "autoCompactWindow"` 保持一致
3. 在 worktree 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過後 commit
4. 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-b23b501f7ba8 --body-file -` 重推 PR，重新 review
5. 只修本任務的問題；不合併、不直接執行 gh、不 prompt platform
