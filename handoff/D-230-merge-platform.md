**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** 18e17d0f805764bc2ddec6b657c093e1cbcb4173
**標題：** D-230: /permissions 寫入本機層，不寫版控 ommd.json（補 lead 重審剩餘 4 項缺項）
**開立：** task_pr.py 2027-01-02 10:08:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-230 PR #1133 重推，補 lead 重審（2027-01-02）指出的剩餘 4 項缺項。

HEAD: 18e17d0f80（同一分支 D-230-swe-20262800，加 commit）

## 4 項修正

1. 預設寫入目標測試（AC-322-01／03）：`d230_sandbox_placeholder.rs` 新增 `permission_add_remove_add_writes_local_not_ommd_placeholder`，呼叫 `permission_add_remove` 在隔離 cwd 放佔位檔與版控設定，核對實際寫到 `.claude/settings.local.json`；`ommd.json` 與 `.claude/settings.json` 不變。
2. 指定測試照情境：`d230_write_location/tests.rs` 改為 `add_rule_custom_target_not_local_layer`（非本機層不觸發 after_create）、`add_rule_local_layer_new_file_writes_successfully`（本機層新檔寫入）、`remove_rule_only_in_ommd_ommd_unchanged`（omod.json 不變）。
3. 改環境變數測試隔離：`permission_add_remove_ommd_settings_file_writes_custom_not_local`、`remove_rule_not_found_shows_list_hint` 移至 CLI 整合測試 `d230_sandbox_placeholder.rs` 並第一行寫 `isolated!();`。
4. `.claude` 目錄符號連結檢查去掉 `#[cfg(unix)]`（`permission_rules.rs` `add_rule_to_file` 與 `remove_rule_from_file`）；`docs/notes/swe/D-230.md` 更正 `/statusline Set` 會寫入 `statusLine` 設定，寫入目標同為 `destination::permission_destination()`。

## 驗證
- `module_lint.py`: MODULE-LINT OK 1689，baseline 未調高
- `cargo test -p oh-my-moda-config --lib d230_write_location`: 7 passed, 0 failed
- `cargo test -p oh-my-moda-cli --test it d230_sandbox_placeholder`: 10 passed, 0 failed

TASKPR OPEN

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
