**Task ID:** MAIN-CI-fail-78fb153c319f
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50433943659，commit 78fb153c319f67c1fd64a775500a44637a107eb9）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> JOB windows-build failure
> FAILED ommd::commands::autocompact::tests::set_percent_writes_settings
> CI FAIL 50433943659 tests=1 ommd::commands::autocompact::tests::set_percent_writes_settings
上次綠的 main push run 之後的 commit（上次綠 f4ac6428a00a）：
- 78fb153c3 wusung：OMMD-WATCH: SA-132 閒置持續，版本相同，無新版，無待派
- e956ab308 wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- 3f5bd5a00 wusung：OMMD-WATCH: SA-132 閒置持續，版本相同，無新版，無待派
- 1e7ac60e7 wusung：OMMD-WATCH: SA-132 閒置持續，版本相同，無新版，無待派
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 78fb153c319f67c1fd64a775500a44637a107eb9 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' f4ac6428a00a..78fb153c319f` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-78fb153c319f-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**判定：** CI FAIL，分類為實作缺陷，須修正（不 revert）。主 tree 上次綠 f4ac6428a00a 之後的 commit 全為 wusung 自動化／watch／收尾提交，非 task PR 合入，因此不歸責任何 task PR。

**失敗根因（推斷）：** `ommd::commands::autocompact::tests::set_percent_writes_settings` 中，測試預置 JSON 鍵名與實作不一致：
- 測試預置 `context.autocompact`（小寫，tests.rs:61）
- 實作 `set_window` 寀讀寫 `context.autoCompactWindow`（camelCase，autocompact.rs:133,167,174,182；與 `oh-my-moda-config` `SETTINGS_KEY = "autoCompactWindow"` 一致）
- 測試讀取亦用 `context.autoCompactWindow`（tests.rs:16）

修正：使測試預置鍵名與實作一致（`autoCompactWindow`），確保設定讀寫路徑統一。

**派出的修正單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-78fb153c319f-verify-fail.md`

**修正步驟（以 swe-fix-start.sh 從 origin/main 開 swe 修正）：**
1. `swe-fix-start.sh MAIN-CI-fail-78fb153c319f` 從 origin/main 開 worktree（CAP+1，main 擋住所有 PR 優先）
2. 修正 `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs`：`set_percent_writes_settings` 測試預置鍵 `autocompact` 改為 `autoCompactWindow`
3. 在 worktree 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過後 commit
4. 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-78fb153c319f` 重推，重新 review
5. 只修本任務的問題；不合併、不直接執行 gh、不 prompt platform
