**Task ID:** SA-142
**PR:** #422 https://github.com/wusung/oh-my-moda/pull/422
**分支：** SA-142-swe-20261884
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-142-swe-20261884
**Head：** 3ba4fe614408cf1df0a8b940e6c0c60581318b7a
**標題：** SA-142: plugin validate bin/ warning
**開立：** task_pr.py 2026-12-20 03:12:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 改了什麼（REQ-133）
- `ommd plugin validate` 新增 `--strict`：任何 warning 使退出碼非零（Lead 裁決；SA-141／REQ-132 沿用同一旗標）。
- 新檔 `commands/plugin/validate/bin_warning.rs`：外掛根目錄 `bin/` 遞迴含至少一個一般檔案（符號連結視為檔案、不跟隨）時輸出到 stderr：
  `warning: <外掛名稱>: bin/ directory contains files (<bin 路徑>); claude.ai rejects plugins with bin/ contents`
  外掛名稱取 `.claude-plugin/plugin.json` 的 `name`，無則用目錄名稱。只做存在性檢查，不讀內容、不執行、無網路。
- `args.rs`（+3）、`plugin/mod.rs`（分派傳 strict）、`validate.rs`（目錄分支呼叫檢查＋`PLG_VALIDATE_STRICT`）。

## 測試
- `cargo check --workspace --tests`：通過。
- 新增測試 8 項全過：單元 `validate/bin_warning/tests.rs` 3 項；整合 `tests/sa142_plugin_validate_bin.rs` 5 項。
- `cargo test --workspace --no-fail-fast`：除以下與本單無關的既有問題外全過：
  - `oh-my-moda-agent` `tool::todo::tests::*`：平行執行時環境變數競爭，`--test-threads=1` 6/6 通過；agent crate 本單未改。
  - `sa201_paste_collapse` 2 項：時序不穩，單獨重跑 4/4 通過。
- `module_lint.py`：`MODULE-LINT OK 329`。

## AC 對照
| AC | 測試 |
|---|---|
| AC-133-01 bin/ 有檔→warning、無 --strict 退出碼 0 | `bin_files_warn_without_strict_exit_zero` |
| AC-133-02 --strict→非零並指明 warning | `bin_files_with_strict_fail` |
| AC-133-03 無 bin/→無 warning | `no_bin_dir_no_warning_even_strict`、單元 `no_bin_dir_no_warning` |
| AC-133-04 空 bin/→無 warning | `empty_bin_dir_no_warning_even_strict`、單元 `empty_bin_dir_no_warning`（含巢狀空目錄） |
| AC-133-05 bin/ 檔案未被執行 | 副作用腳本 marker 檔在兩個整合測試中都不存在 |
| Lead 裁決：符號連結視為檔案 | `symlink_in_bin_counts_as_file` |

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #422 4e66480040c3d4a1c09504977a33dac57c4afe74（pr_merge.py）
