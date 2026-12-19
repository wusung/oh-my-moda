**Task ID:** MAIN-CI-fail-b23b501f7ba8
**PR:** #378 https://github.com/wusung/oh-my-moda/pull/378
**分支：** MAIN-CI-fail-b23b501f7ba8-swe-20261805
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b23b501f7ba8-swe-20261805
**Head：** 237afc0b24a44378eef9996af1dc3b41bbccd3e5
**標題：** MAIN-CI-fail-b23b501f7ba8: autocompact 設定鍵名一致確認，set_percent_writes_settings 通過
**開立：** task_pr.py 2026-12-19 14:25:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** MAIN-CI-fail-b23b501f7ba8
**分支:** MAIN-CI-fail-b23b501f7ba8-swe-20261805
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b23b501f7ba8-swe-20261805
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b23b501f7ba8-verify-fail.md

## 本次修正與原因
CI NEWFAIL：`ommd::commands::autocompact::tests::set_percent_writes_settings`（build-test job）。verify-fail.md 認為 PR #370 將測試預置鍵從 `autoCompactWindow` 改為 `autocompact`，與實作不一致。

經確認，本 worktree（從 main edae3a2d0 開出，HEAD 237afc0b2）的 `crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 第 67 行已為 `autoCompactWindow`，與實作 `set_window` / `SETTINGS_KEY` 一致；缺陷在此快照無法重現，未作程式碼修改。
- `cargo test -p oh-my-moda-cli set_percent_writes_settings`：1 passed
- `cargo check --workspace --tests`：通過（僅警告，無錯誤）
- `cargo test --workspace --no-fail-fast`：全綠，exit code 0

本任務為純文件任務，僅新增筆記 `oh-my-moda/docs/notes/swe/MAIN-CI-fail-b23b501f7ba8.md` 記錄結果、根因與教訓（commit 237afc0b2）。crates/ 無程式碼異動。

## `git log --oneline main..HEAD`
237afc0b2 MAIN-CI-fail-b23b501f7ba8: 純文件任務，補 PR 說明「純文件：是」；autocompact 測試鍵名已與實作一致，set_percent_writes_settings 通過

## 驗收條件
- `cargo check --workspace --tests` 通過（已驗證）
- `cargo test --workspace --no-fail-fast` 全綠（已驗證）
- 僅修本任務的問題；不合併、不直接執行 gh、不 prompt platform；推進器之後會關本 tab

**純文件：** 是

**已合入：** PR #378 68993e21c2d91868563502701d83d172e2e25513（pr_merge.py）

**封存註記：** MAIN-CI-fail-b23b501f7ba8 作廢，移 handoff/archive/（lead，2026-12-19）。
原因：分支 MAIN-CI-fail-b23b501f7ba8-swe-20261805 已透過 PR #378 合入 main（merge commit 68993e21c，修正 commit 237afc0b2），本地無對應 worktree、無本地分支（僅 remotes/origin/…，不操作遠端參照）。依 MERGE-UNKNOWN-procedure-lead.md Step 4 判定作廢，歸檔至此；autocompact 測試鍵名修正（autoCompactWindow）已與 main 同步，無待合併之 diff。
