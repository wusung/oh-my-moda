**Task ID:** SA-127
**PR:** #1095 https://github.com/wusung/oh-my-moda/pull/1095
**分支：** SA-127-swe-20262773
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-20262773
**Head：** 6a44e2e5e43da1e20d9195eaa6ff3a5d63648676
**標題：** SA-127 設定檔中無法載入的 hook 只移除有錯的那一項並逐一警告，找不到執行檔時啟動警告
**開立：** task_pr.py 2026-12-31 19:07:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-127
分支: SA-127-swe-20262773
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-127-swe-20262773
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-127-swe-20262773.md

git log --oneline main..HEAD:
6a44e2e5e Merge branch 'main' into SA-127-swe-20262773
999977b86 SA-127: hook 結構錯誤改為逐項回報，更新既有測試的期望值
9c1d263ac Merge branch 'main' into SA-127-swe-20262773
b0346d415 SA-127: 改寫端到端測試，沿用既有測試環境
217b1a833 SA-127: hook 載入警告的測試與文件
339728f77 SA-127: 執行檔警告顯示完整路徑，簡化檢查
09313e127 SA-127: 啟動時警告找不到執行檔的 hook
017f864b2 SA-127: 修正 hook 結構檢查的訊息與測試
c88b14ca4 SA-127: 只移除無法載入的 hook，其他照常執行

改動檔與原因:
- crates/oh-my-moda-config/src/settings/hook_shape.rs（新）：hook 結構檢查（event_error / group_error / hook_error / missing_programs）
- crates/oh-my-moda-config/src/settings/hook_on_failure.rs：drop_invalid 改為只移除有錯的事件／群組／hook，其他照常執行
- crates/oh-my-moda-config/src/settings/hook_on_failure/tests.rs：追加單元測試
- crates/oh-my-moda-config/src/settings/hook_shape/tests.rs（新）：三個檢查函式的合法與不合法例子
- crates/oh-my-moda-config/src/settings/hook_policy.rs：unsupported_warnings 之後呼叫 missing_programs，警告找不到執行檔的 hook
- crates/oh-my-moda-config/src/settings.rs：註冊 mod hook_shape（字母序）
- crates/oh-my-moda-cli/tests/it/sa127_hook_load_warnings.rs（新）：端到端測試（managed / user 層警告、缺執行檔警告、PreToolUse fail-closed）
- crates/oh-my-moda-cli/tests/it/main.rs：登記 sa127_ 測試模組（字母序）
- docs/usage.md：補「無法載入的 hook」一節（v0.12.0 起，尚未出版）
- docs/notes/swe/SA-127.md（新）：規則與檔案位置筆記，不寫測試結果
- docs/requirements/backlog.md：狀態與註記更新

驗收條件（依交接單）:
- FR-118-01：managed settings 中的 hook 無法載入時要警告，不可靜默略過。
- FR-118-03：`-p`／headless 以 stderr 呈現同一警告。
- FR-118-04：警告含來源檔案路徑、事件類型、失敗原因類別。
- FR-118-05：不得印出 hook 命令全文或環境變數值。
- FR-118-06：載入失敗不中止啟動，其餘 hooks 照常生效。
- NFR-118-02：警告有固定前綴（供 CI 擷取）。
- AC-118-01：找不到執行檔時啟動警告。
- 本機 cargo check oh-my-moda-config / oh-my-moda-cli 皆通過；module_lint 通過。

本機 cargo check 與 cargo test 在 commit 前已通過；不合併、不直接執行 gh、不移除 worktree。
