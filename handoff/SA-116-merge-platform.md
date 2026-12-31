**Task ID:** SA-116
**PR:** #1100 https://github.com/wusung/oh-my-moda/pull/1100
**分支：** SA-116-swe-20262778
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-116-swe-20262778
**Head：** 1b2b4f07a43d2b4b18e93b2ced266e302aa1f98d
**標題：** SA-116：新增互動模式 /status 指令（顯示版本、模型、帳號與連線狀態）
**開立：** task_pr.py 2026-12-31 19:41:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-116
分支：SA-116-swe-20262778
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-116-swe-20262778
交接單路徑：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-116-swe-20262778.md

git log --oneline main..HEAD：
1b2b4f07a Merge branch 'main' into SA-116-swe-20262778
ec4275b49 SA-116: 修正編譯與 /statusline 誤判，補齊端到端測試與使用說明
a3896184a SA-116: 新增 /status

改了哪些檔與原因：
- docs/notes/swe/SA-116.md：新增設計筆記（worktree 根目錄外層 docs）。
- crates/oh-my-moda-agent/src/slash_commands.rs：/help 在 /stats 之後加一行 /status 說明。
- crates/oh-my-moda-agent/src/slash_commands/registry.rs：字母序加 cmd("/status", Unavailable)，使 -p 回不可用。
- crates/oh-my-moda-agent/src/slash_commands/registry/unsupported.rs：從 COMMANDS 移除 "/status"。
- crates/oh-my-moda-agent/src/slash_commands/registry/tests.rs：補隨 ec4275b49 的 registry 變更。
- crates/oh-my-moda-cli/src/interactive.rs：加 mod status_view；主迴圈 /model 分支之後加 status_view::command(...) 分派（壓縮為單行避免超過函式行數上限）。
- crates/oh-my-moda-cli/src/interactive/status_view.rs：新增 command/collect/render/check_connection，持 agent 鎖時不跨 await，連線檢查最後印出。
- crates/oh-my-moda-cli/src/interactive/status_view/tests.rs：render 對齊、省略列、控制字元移除三個單元測試。
- crates/oh-my-moda-cli/tests/it/d185_queue_invalid.rs、d198_queue.rs、d198_queue_edges.rs：把不存在指令 /status 換成 /stickers（只換指令名稱，不改斷言）。
- crates/oh-my-moda-cli/tests/it/main.rs：字母序登記 mod sa116_status。
- crates/oh-my-moda-cli/tests/it/sa116_status.rs：端到端測試（正常、切換模型、連不上、逾時、不洩漏、-p）。
- crates/oh-my-moda-config/src/settings/model_access/key_policy.rs：display_host 改為 pub，供 status_view 呼叫。
- oh-my-moda/docs/usage.md：加 /status 小節（v0.12.0 起，尚未出版）。

驗收條件：
- /status 顯示版本（與 ommd --version 相同）、Model：設定的模型、Session kind: interactive、Connection: OK；Stub::posts() 為 0（不送對話請求）。
- /model 切換後 Model：更新為新模型。
- 端點連不上顯示 Connection: failed (，不含 OK；逾時 5 秒後顯示 unknown (no response within 5s)，之後仍可輸入。
- 金鑰與 user:pass@ 端點不洩漏到畫面。
- ommd -p "/status" 回 /status isn't available in this environment.，結束碼 0，無請求。
- .rs ≤ 800 行、函式 ≤ 100 行；module_lint 通過；測試在 GitHub 前景逐一通過（sa116_、d198_、d185_、sa318_、oh-my-moda-agent --lib）。

本任務非純文件，不加「**純文件：** 是」；crates 凈增而非刪超過 150 行，不加「**大量刪除：**」。
