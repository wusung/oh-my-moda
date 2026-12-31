**Task ID:** D-210
**PR:** #1099 https://github.com/wusung/oh-my-moda/pull/1099
**分支：** D-210-swe-20262774
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-210-swe-20262774
**Head：** c77d67776b13f7efaf3f41bfd8184d5ecbe600b4
**標題：** D-210: add-json 只有 url 沒有 type 時拒絕，不寫入設定
**開立：** task_pr.py 2026-12-31 19:09:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-210
分支: D-210-swe-20262774
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-210-swe-20262774
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-210-swe-20262774.md

git log --oneline main..HEAD:
c77d67776 Merge branch 'main' into D-210-swe-20262774
fd7f9c622 D-210: 端到端測試逐字比對錯誤訊息
b458f8fc4 D-210: add-json 只有 url 沒有 type 時拒絕，不寫入設定

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/add_json.rs：新增 D-210 檢查（只有 url、沒有 type/空白 且無 command 時 bail 結束碼 1、不寫入設定；訊息比照 CC 2.1.357），不改 McpTransport::resolve（既有設定檔與 --mcp-config 維持 D-207）。
- .../add_json/tests.rs：新增單元測試（url 無 type / type 空白 拒絕；http/sse/ws 加 url、只有 command、command+url 成功）。
- .../tests/it/d210_add_json_type.rs（新）：端到端測試（只有 url / url＋type 空白 → 結束碼 1、訊息逐字比對、設定檔無該伺服器、原有伺服器不變；對照 http/sse/ws/命令/命令+url 成功；只有 url 的伺服器 mcp get 仍顯示 http，D-207 不變），已登記在 tests/it/main.rs。
- .../tests/it/d207_mcp_server_type.rs：將「只有 url」的 add-json 列改為預期失敗（D-210 變更），其餘斷言不變。
- docs/usage.md：add-json 判定標記為例外，僅 url 無 type 時改為 D-210（結束碼 1、不寫入，v0.12.0 起）。
- docs/notes/swe/D-210.md（新）：做法與測試結果筆記。
- oh-my-moda/docs/requirements/backlog.md：D-210 狀態 Pending→In Progress、指派 swe-ommd（由併入 main 時帶入）。

驗收條件：
- 只有 url → 結束碼 1、設定檔沒有該伺服器（單元 + 端到端測試）。
- type 為 http、sse、ws 加 url，以及只有 command、command+url → 照常註冊，寫入的 type 正確（單元 + 端到端測試）。
- 訊息比照 CC：`MCP server '<name>': Invalid configuration: it has a "url" but no "type". Add "type": "http" (or "sse" / "ws").`（逐字比對）。
- 既有設定檔與 --mcp-config 的判定維持 D-207，不受影響（d207 的 get onlyurl 仍顯示 http）。
- module_lint OK、quick_test check oh-my-moda-cli 通過。

本任務含程式碼與文件變更，非純文件、非純設定，無大量刪除 crates。
TASKPR OPEN
