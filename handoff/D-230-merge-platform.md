**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** df88fded441ae0bad7e652fa488442605a749a7e
**標題：** D-230: /permissions 寫入本機層，不寫版控 ommd.json（補齊第 4 點測試缺項）
**開立：** task_pr.py 2027-01-02 08:42:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-230 PR #1133 重推，補齊 lead 重審（df3859e08a，2027-01-02）指出的第 4 點缺項。

HEAD: df88fded44（同一分支 D-230-swe-20262800，加 commit）

## 5 類缺項現狀

1. `-p /permissions add|remove` 不得寫設定檔：`registry.rs:62` = `Unavailable`；`print_local.rs` 移除 `/permissions` 本機處理與 `err` 欄位；`print_stream.rs` 移除 `err: false`；sa027/sa318/registry/tests 不可用清單加入 `/permissions`；`d230_sandbox_placeholder.rs` 改 library 層測試。✓
2. 既有 `.claude/` 不得改 0700，寫入不得穿過目錄符號連結：`add_rule_to_file` 僅新建目錄時設 0700；`.claude/` 目錄符號連結拒寫；`remove_rule_from_file` 同樣拒絕。`d230_write_location/tests.rs` 新增 2 測試；`permission_rules/tests.rs` 新增 2 測試。✓
3. `docs/usage.md`：還原 `oh-my-moda/docs/usage.md` 為 stub，根目錄 `docs/usage.md` 補 `/permissions add|remove` 寫入位置章節。✓
4. 補上次第 3、5 點指定的測試（本次 commit）：`permission_add_remove_ommd_settings_file_writes_custom_not_local`、`remove_rule_not_found_shows_list_hint`、`remove_rule_only_in_ommd_ommd_unchanged`。✓
5. `sandbox_placeholder/tests.rs:63` symlink 加 `#[cfg(unix)]`；`docs/notes/swe/D-230.md` statusline 敘述更正。✓

## 驗證
- `module_lint.py`: MODULE-LINT OK 1689，baseline 未調高
- `quick_test.py check oh-my-moda-config --lib`: QUICK PASS
- `cargo test -p oh-my-moda-config --lib d230_write_location`: 7 passed, 0 failed
- `cargo test -p oh-my-moda-config --lib permission_rules`: 169 passed, 0 failed
- `cargo test -p oh-my-moda-config --lib sandbox_placeholder`: 7 passed, 0 failed

TASKPR OPEN

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
