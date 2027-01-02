**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** 057c703291785a7c1bdb102fb5c9c9c23a620739
**標題：** D-230: /permissions 寫入本機層，不寫版控 ommd.json（補 lead 重審剩餘 2 項缺項）
**開立：** task_pr.py 2027-01-02 11:43:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-230 PR #1133 重推，補 lead 重審（2027-01-02）指出的剩餘 2 項缺項。

HEAD: 057c703291（同一分支 D-230-swe-20262800，加 commit）

## 2 項修正

1. after_create 忽略檔寫入測試：CLI 整合測試 d230_sandbox_placeholder.rs 新增
   permission_add_remove_local_layer_new_file_writes_global_ignore（本機層新檔 →
   全域忽略檔含 **/.claude/settings.local.json，FR-322-03、OQ-2）與
   permission_add_remove_ommd_settings_file_ignore_unchanged（OMMD_SETTINGS_FILE
   指到不存在的檔 → 忽略檔不變），使用 isolated!() 隔離 HOME/git 全域設定。
2. 忽略檔寫入失敗提醒：permission_rules.rs add_rule_to_file 中 after_create 失敗時
   不再 let _= 丟棄，改回傳 AddOutcome::Added { ignore_warning }；destination.rs
   permission_add_remove 將警告寫入回覆訊息（比照 session_rules.rs:61）；相關測試斷言
   更新為 AddOutcome::Added { ignore_warning: None }。
- docs/notes/swe/D-230.md 順手更正 statusline 敘述：/statusline Set 用 writable_settings_path()
 （跳過沙箱佔位檔），非 permission_destination()。

## 驗證
- module_lint.py: MODULE-LINT OK 1690，baseline 未調高
- cargo test -p oh-my-moda-config --lib d230_write_location: 7 passed, 0 failed
- cargo test -p oh-my-moda-cli --test it d230_sandbox_placeholder: 12 passed, 0 failed

TASKPR OPEN

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
