**Task ID:** SA-417
**PR:** #1243 https://github.com/wusung/oh-my-moda/pull/1243
**分支：** SA-417-swe-20263103
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-417-swe-20263103
**Head：** 5d9fc2f442c8a0f30680d983569e98a0531087f7
**標題：** SA-417: 不合規的 MCP schema 不讓請求失敗
**開立：** task_pr.py 2027-01-02 16:33:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-417
分支：SA-417-swe-20263103
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-417-swe-20263103/oh-my-moda
派工單：handoff/SA-417-swe-20263103.md

git log --oneline main..HEAD：
5d9fc2f442 SA-417: 不合規的 MCP schema 不讓請求失敗（第 3 批：整合測試、stub、文件）
ab540069d5 SA-417: MCP 被排除工具的模型告知段（第 2 批）
d9d1015aa6 SA-417: MCP input schema 攤平、排除與接線（第 1 批）

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/tool/mcp/catalog.rs：修正 set_server 中 `retain` 閉包對 `&NamedTool` 賦值 `definition` 的編譯問題，改為建立新 `Vec<NamedTool>`（commit 3 所需；否則不編譯）。
- crates/oh-my-moda-cli/tests/fixtures/sa305_mcp_server.py：加入 `STUB_SCHEMAS` 環境變數，支援每工具自訂 inputSchema（缺漏時用預設）。
- crates/oh-my-moda-cli/tests/it/main.rs：依字母序登記 `mod sa417_mcp_schema;`。
- crates/oh-my-moda-cli/tests/it/sa417_mcp_schema.rs：新增 SA-417 整合測試，涵蓋 FR-287-12～15、AC-287-14～17、D1～D4。
- docs/usage.md：補 MCP schema 相容章節（v0.12.0 起，尚未出版）。
- docs/notes/swe/SA-417.md：SA-417 筆記。

驗收條件：
- module_lint：MODULE-LINT OK 1721，無新違規；測試檔已登記於 tests/it/main.rs。
- 三個 commit 連續完成（各先寫測試再實作），訊息以 `SA-417:` 開頭，只加自己改的檔。
- 本機未跑 cargo（任務禁止），編譯正確性以 CI/GitHub runner 為準。

不合規的 MCP 工具 input schema 攤平、排除，不讓整個模型請求失敗；壞工具不拖垮同伺服器其他工具，並以 `# Unavailable MCP Tools` 段告知模型名稱、伺服器與原因。
