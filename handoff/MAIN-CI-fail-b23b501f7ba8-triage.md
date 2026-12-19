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

## Reply（MERGE-UNKNOWN-procedure-lead.md Step 6）

**結果：** 合併單 `handoff/MAIN-CI-fail-b23b501f7ba8-merge-platform.md` 已作廢歸檔。

**事實核對（Steps 1-3）：**
- merge-platform.md 存在，PR #378，分支 MAIN-CI-fail-b23b501f7ba8-swe-20261805，head 237afc0b2，標題「MAIN-CI-fail-b23b501f7ba8: autocompact 設定鍵名一致確認，set_percent_writes_settings 通過」，純文件：是
- 無本地 worktree（worktree list 無輸出），無本地分支（僅 remotes/origin/MAIN-CI-fail-b23b501f7ba8-swe-20261805，不操作遠端參照）
- main 上有相關 commit：PR #378 合併 commit 68993e21c、修正 commit 237afc0b2、合入收尾報告 d160de1f1、收尾完成 23cbdf3c5，分支已合入 main
- backlog：無 MAIN-CI-fail-b23b501f7ba8 獨立入口

**Step 4（裁決）：** 作廢。程式碼修正（autocompact 測試鍵名 autoCompactWindow 與實作一致，set_percent_writes_settings 通過）已與 main 同步，無待合併之 diff。

**Step 5（merge_facts 驗證）：** 檔案已移至 handoff/archive/（commit a4cbd4892），`ls handoff/archive/MAIN-CI-fail-b23b501f7ba8-merge-platform.md` 確認存在。PR #378 已合入 main（merge commit 68993e21c），與 triage 所記 branch/head 相符。

**Step 6（commit）：** 移 handoff/archive/MAIN-CI-fail-b23b501f7ba8-merge-platform.md，追加封存註記（lead，2026-12-19），已於主 tree commit `a4cbd4892`（僅提交該檔，`-- handoff/archive/MAIN-CI-fail-b23b501f7ba8-merge-platform.md`）。

**結案：** 無待合併之程式碼，此單結案，不派新 swe、不開新 PR。
