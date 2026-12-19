**Task ID:** SA-267
**PR:** #398 https://github.com/wusung/oh-my-moda/pull/398
**分支：** SA-267-swe-20261846
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-267-swe-20261846
**Head：** 973cc1c40ca691f4ef783406e0033313e8378137
**標題：** MCP 伺服器事件訂閱：依 OQ-1 裁決不支援伺服器主動推送，僅維持 MCP client outbound
**開立：** task_pr.py 2026-12-19 21:36:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-267
分支: SA-267-swe-20261846
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-267-swe-20261846
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-267-swe-20261846.md
Head: 973cc1c40 (1 commit ahead of main)

git log --oneline main..HEAD:
973cc1c40 SA-267: 記錄 MCP 伺服器事件訂閱不支援（OQ-1 已裁決）

改了哪些檔與原因：
- docs/notes/swe/SA-267.md（新增）：記錄 REQ-261 MCP 伺服器事件訂閱的 OQ-1 裁決與實作結果。OQ-1 由 lead 裁決（2026-12-17）：不支援伺服器主動事件推送，omod 僅作為 MCP client 主動連線 MCP server（stdio / HTTP-SSE outbound），現有架構無 MCP server 模式與事件訂閱端點；McpTool 與 McpConfig 僅處理 outbound 連線（crates/oh-my-moda-config/src/mcp.rs、crates/oh-my-moda-agent/src/tool/mcp.rs、crates/oh-my-moda-cli/src/commands/mcp/）。依裁決不新增 server 模式、SSE 事件端點、訂閱管理或事件分派到會話；若 PM 決定納入 M3，屬架構層擴展，非本任務範圍。實作由 moda swe 執行，不派 swe-ommd，不需通知 coordinator。

驗收條件：
- cargo check --workspace --tests：通過（僅既有警告，無錯誤）
- cargo test --workspace --no-fail-fast：通過（exit 0，全綠）

**純文件：** 是

**已合入：** PR #398 0fcba71e1e1691c7342aab99eeed9b309903663d（pr_merge.py）
