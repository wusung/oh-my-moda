**Task ID:** MAIN-CI-fail-78fb153c319f
**PR:** #368 https://github.com/wusung/oh-my-moda/pull/368
**分支：** MAIN-CI-fail-78fb153c319f-swe-20261797
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-78fb153c319f-swe-20261797
**Head：** e490eacd1100f3c7609fdb9abe4af8fe100b1114
**標題：** 修正 autocompact 設定寫入驗證測試的鍵名不一致（autocompact → autoCompactWindow）
**開立：** task_pr.py 2026-12-19 11:20:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** MAIN-CI-fail-78fb153c319f
**分支:** MAIN-CI-fail-78fb153c319f-swe-20261797
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-78fb153c319f-swe-20261797
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-78fb153c319f.md
**驗收條件:** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在本機全部通過（CI 仍為最終判定，使用者 2026-12-14）。

## 本次修正與原因
CI 失敗：`ommd::commands::autocompact::tests::set_percent_writes_settings`（run 50433943659；參考 handoff/MAIN-CI-fail-78fb153c319f-verify-fail.md）。
根因：測試預置鍵 `context.autocompact`（小寫）與實作 `set_window` 寫入／讀取鍵 `context.autoCompactWindow`（oh-my-moda-config `SETTINGS_KEY`，camelCase）不一致；寫入後讀回 `None`，斷言 `Some("80%")` 失敗。
修正：`crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 將測試預置鍵 `autocompact` 改為 `autoCompactWindow`，與實作及 `SETTINGS_KEY` 一致；新增 `docs/notes/swe/MAIN-CI-fail-78fb153c319f.md` 2026-12-19 筆記（結果／根因／教訓）。修正與筆記同一個 commit。

## 本機驗證（git log --oneline main..HEAD）
e490eacd1 MAIN-CI-fail-78fb153c319f: 修正 autocompact 設定寫入驗證測試的鍵名不一致

- `cargo check --workspace --tests`：Finished，無錯誤（僅既有警告）。
- `cargo test --workspace --no-fail-fast`：1107 passed，0 failed；`commands::autocompact::tests::set_percent_writes_settings ... ok`。

**已合入：** PR #368 7476e7acc4c3d90505cfc8b7375d3ce1a34e8d6e（pr_merge.py）
