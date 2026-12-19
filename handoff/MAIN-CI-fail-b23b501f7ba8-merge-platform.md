**Task ID:** MAIN-CI-fail-b23b501f7ba8
**PR:** #372 https://github.com/wusung/oh-my-moda/pull/372
**分支：** MAIN-CI-fail-b23b501f7ba8-swe-20261805
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b23b501f7ba8-swe-20261805
**Head：** 3b0819902c03415eb377004895d809a8ecd059e9
**標題：** MAIN-CI-fail-b23b501f7ba8: autocompact 設定鍵名一致確認，set_percent_writes_settings 通過
**開立：** task_pr.py 2026-12-19 14:05:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** MAIN-CI-fail-b23b501f7ba8
**分支:** MAIN-CI-fail-b23b501f7ba8-swe-20261805
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b23b501f7ba8-swe-20261805
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b23b501f7ba8-verify-fail.md

## 本次修正與原因
CI NEWFAIL：`ommd::commands::autocompact::tests::set_percent_writes_settings`（build-test job）。verify-fail.md 認為 PR #370 將測試預置鍵從 `autoCompactWindow` 改為 `autocompact`，與實作 `set_window`／`oh-my-moda-config SETTINGS_KEY = "autoCompactWindow"` 不一致。

經確認，本 worktree（HEAD b23b501f7，即 PR #370 合併後的 main）中 `crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 讀寫鍵已為 `autoCompactWindow`；`git diff b23b501f7^1 b23b501f7` 對該檔無異動；缺陷在此快照中無法重現，未作代碼修改。
- `cargo test -p oh-my-moda-cli set_percent_writes_settings`：1 passed
- `cargo check --workspace --tests`：通過（僅警告，無錯誤）
- `cargo test --workspace --no-fail-fast`：全綠，exit code 0

僅新增筆記 `docs/notes/swe/MAIN-CI-fail-b23b501f7ba8.md` 記錄結果、根因與教訓（修正與筆記同一 commit 3b0819902）。
**純文件：** 是

## `git log --oneline main..HEAD`
3b0819902 MAIN-CI-fail-b23b501f7ba8: 確認 autocompact 設定讀寫鍵名一致，set_percent_writes_settings 通過；本快照無法重現 CI NEWFAIL

## 驗收條件
- `cargo check --workspace --tests` 通過（已驗證）
- `cargo test --workspace --no-fail-fast` 全綠（已驗證）
- 僅修本任務的問題；不合併、不直接執行 gh、不 prompt platform；推進器之後會關本 tab

**已合入：** PR #372 184111cde36b5e8710746fd7db638a803cc77699（pr_merge.py）
