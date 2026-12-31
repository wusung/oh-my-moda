**Task ID:** SA-127
**PR:** #1095 https://github.com/wusung/oh-my-moda/pull/1095
**分支：** SA-127-swe-20262773
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-20262773
**Head：** 9c1d263acd8bb2197f4d6d05d863c2b1d2829e29
**標題：** SA-127：無法載入的 hook 逐一警告，不影響其他 hook
**開立：** task_pr.py 2026-12-31 18:32:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-127
分支：SA-127-swe-20262773
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-20262773
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-127-swe-20262773.md

git log --oneline main..HEAD：
9c1d263ac Merge branch 'main' into SA-127-swe-20262773
b0346d415 SA-127: 改寫端到端測試，沿用既有測試環境
217b1a833 SA-127: hook 載入警告的測試與文件
339728f77 SA-127: 執行檔警告顯示完整路徑，簡化檢查
09313e127 SA-127: 啟動時警告找不到執行檔的 hook
017f864b2 SA-127: 修正 hook 結構檢查的訊息與測試
c88b14ca4 SA-127: 只移除無法載入的 hook，其他照常執行

改了哪些檔與原因：
- crates/oh-my-moda-config/src/settings/hook_shape.rs（新）：hook 結構檢查（event_error/group_error/hook_error）與 missing_programs（找不到執行檔、不是可執行的檔案）。
- crates/oh-my-moda-config/src/settings/hook_on_failure.rs：drop_invalid 改為逐事件 clean_event，只移除有錯的項目；PreToolUse 錯誤時同檔 permissions 維持 fail-closed；hook_errors 不改。
- crates/oh-my-moda-config/src/settings/hook_policy.rs：apply 在 hook_events::unsupported_warnings 之後呼叫 hook_shape::missing_programs（// SA-127）。
- crates/oh-my-moda-config/src/settings.rs：依字母序加 mod hook_shape;（crate 內可見）。
- crates/oh-my-moda-config/src/settings/hook_shape/tests.rs 與 hook_on_failure/tests.rs：單元測試。
- crates/oh-my-moda-cli/tests/it/sa127_hook_load_warnings.rs（新）：端到端測試；登記於 tests/it/main.rs。
- docs/usage.md：hook 設定一節加「無法載入的 hook」（v0.12.0 起，尚未出版）。
- docs/notes/swe/SA-127.md（新）：記錄規則與檔案位置，不寫測試結果。

驗收條件：
- 設定檔中無法載入的 hook 逐一警告，不影響其他 hook（FR-118-01/06、AC-118-01）。
- 每個錯誤一行，訊息含設定檔完整路徑與位置（例如 hooks.UserPromptSubmit.0.hooks.1.command），不含命令／參數／環境變數值。
- PreToolUse 出錯時同檔 permissions 不套用並 fail-closed；Stop 錯誤不影響 permissions。
- 找不到執行檔只警告，不移除 hook，也不改變執行時的處理。
- 本機 cargo check oh-my-moda-config / oh-my-moda-cli 已通過；測試在 GitHub 執行。

**純文件：** 否（含程式碼與測試）

Co-Authored-By: Claude Code <noreply@anthropic.com>
