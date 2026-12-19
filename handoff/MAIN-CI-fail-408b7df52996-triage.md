**Task ID:** MAIN-CI-fail-408b7df52996
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #367 合入 main（merge commit 408b7df52996559b8ab32753eb73411e63f05c0b）後，main push 的 CI 失敗，且相對合併前的基準（408b7df52996559b8ab32753eb73411e63f05c0b^1）是新失敗：
> CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50440955127 base=50438519239
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 408b7df52996559b8ab32753eb73411e63f05c0b --timeout 0 --baseline 408b7df52996559b8ab32753eb73411e63f05c0b^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 408b7df52996559b8ab32753eb73411e63f05c0b` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**判定：** CI NEWFAIL（build-test failure），分類為實作缺陷，須修正（不 revert）。失敗測試 `ommd::commands::autocompact::tests::set_percent_writes_settings` 與 MAIN-CI-fail-78fb153c319f 相同（autocompact 設定讀寫鍵名不一致）。PR #367 合入 main 後，相對基準 run 50438519239（綠）出現新失敗。

**CI 結果（ci-result.sh 真實輸出）：**
```
RUN 50440955127 commit=408b7df52996559b8ab32753eb73411e63f05c0b
JOB changes success
JOB lint success
JOB windows-build failure
JOB scripts-e2e success
JOB fmt success
JOB deps success
JOB build-test failure
JOB release-bin skipped
FAILED ommd::commands::autocompact::tests::set_percent_writes_settings
BASE 50438519239 failed=0
CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50440955127 base=50438519239
```

**合入內容（`git show --stat 408b7df52996559b8ab32753eb73411e63f05c0b`）：**
```
Merge pull request #367 from wusung/FIX-instance-test-real-herdr-swe-20261790
[FIX-instance-test-real-herdr-swe-20261790] FIX-instance-test-real-herdr: 測試不得呼叫真 herdr，注入 herdr 執行檔路徑
 oh-my-moda/crates/oh-my-moda-cli/src/instance.rs   | 29 +++++---
 .../crates/oh-my-moda-cli/src/instance/tests.rs    | 13 +---
 .../crates/oh-my-moda-cli/tests/instance.rs | 79 ++++++++++------------
 .../docs/notes/swe/FIX-instance-test-real-herdr.md | 17 +++++
 4 files changed, 75 insertions(+), 63 deletions(-)
```
PR #367 改的是 instance.rs，不涉及 autocompact；但合併後 autocompact 測試失敗，說明 autocompact 設定讀寫路徑在合併後的 main 上仍未達到一致。

**派出的修正單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-408b7df52996-verify-fail.md`

**派出的 swe：** `swe-20261804`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-408b7df52996-swe-20261804`（已由 swe-fix-start.sh 從 origin/main 新開，分支 `MAIN-CI-fail-408b7df52996-swe-20261804`）

**修正步驟（swe-20261804 執行）：**
1. Read `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-408b7df52996-verify-fail.md`，找出失敗項目與建議修正點
2. 修正 `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 的 `set_percent_writes_settings` 測試，使預置鍵名與實作 `set_window`（`autocompact.rs`）及 `oh-my-moda-config` `SETTINGS_KEY = "autoCompactWindow"` 保持一致
3. 在 worktree 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過後 commit
4. 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-408b7df52996 --body-file -` 重推 PR，重新 review
5. 只修本任務的問題；不合併、不直接執行 gh、不 prompt platform

**Merge-platform 封存（MERGE-UNKNOWN-procedure-lead，2026-12-19）：**
經事實核對，分支 MAIN-CI-fail-408b7df52996-swe-20261804 無本地 worktree、無本地分支（僅有 remotes/origin/MAIN-CI-fail-408b7df52996-swe-20261804，不操作遠端參照）；main 上有 MAIN-CI-fail-408b7df52996 相關 commit（PR #371 合併 commit c83ca2972、修正 commit debc3f272、合入收尾報告 3040d22cc、收尾完成 ed6b7d217），分支已合入 main；合併單自記「已合入：PR #371 c83ca29729183ddbc0fe6440c672ac3e703fa83c（pr_merge.py）」。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。**派給誰：** 無（已作廢，無須派工）**交接單路徑：** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-CI-fail-408b7df52996-merge-platform.md
