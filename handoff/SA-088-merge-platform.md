**Task ID:** SA-088
**PR:** #259 https://github.com/wusung/oh-my-moda/pull/259
**分支：** SA-088-swe-20261569
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261569
**Head：** 298c74ec73c994759fc53c5d1cf2b38df5d2ab9f
**標題：** SA-088: 修正 import 子命令驗收缺陷
**開立：** task_pr.py 2026-12-17 09:15:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-088
**分支:** SA-088-swe-20261569
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261569
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-088-swe-20261569.md

`git log --oneline main..HEAD`:
298c74ec SA-088: 修正 import 子命令驗收缺陷（獨立函式，避免擴大既有函式）

## 改動檔與原因
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/import.rs`：`build_plan_at` 改為接受 `target_path: &Path` 參數，不再讀程序全域 `OMMD_SETTINGS_FILE`（經 `writable_settings_path()`），消除多測試並行 `env::set_var` 互相覆蓋的競態；由 `build_plan` 傳入 `writable_settings_path()`。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/import/tests.rs`：各 `build_plan_at(...)` 呼叫補傳 `&iso.settings_path()`，使測試目標路徑與 tempdir 一致。
- `docs/notes/swe/SA-088.md`：追加 `## 2026-12-17 swe-20261569 Redo` 筆記（結果／根因／教訓，僅事實）。

## 驗收條件（REQ-068 AC-068-01~05）
- `cargo check --workspace --tests`：EXIT=0
- `cargo test --workspace --no-fail-fast`：TEST_EXIT=0（AC 整合測試 4/4、import 單元測試 12/12 全通過）
- `python3 -I scripts/py/module_lint.py`：LINT_EXIT=0，`MODULE-LINT OK 204`
- AC-068-01 `ommd import codex --dry-run`：列出匯入項目，無檔案系統變更（ac_068_01_dry_run_lists_items_and_writes_nothing PASS）
- AC-068-03 非互動 `--yes` 無 digest 失敗並提示 `--yes=<digest>`；錯誤 digest 拒絕且不寫入（ac_068_03 PASS）
- AC-068-05 `ommd import foobar` 非零退出並列出合法來源 codex/gemini/cursor（ac_068_05 PASS）
- AC-068-04 重複匯入標示「略過（已存在）」（apply_plan_skips_existing_key PASS）

這是 Redo（驗收失敗退回）輪次，僅修本任務的 import 子命令缺陷，未碰其他功能。

**已合入：** PR #259 bbf52c99f1d06e21e78acd5360c422ca0c9f8b41（pr_merge.py）
