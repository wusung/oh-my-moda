**Task ID:** SA-361
**PR:** #1216 https://github.com/wusung/oh-my-moda/pull/1216
**分支：** SA-361-swe-20262985
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
**Head：** 9d9599378162735b5c83dfc1e22a0abc81be8506
**標題：** SA-361 headersHelper 欄位、來源標記與執行器（Commit 1）
**開立：** task_pr.py 2027-01-01 21:34:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-361
分支: SA-361-swe-20262985
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985/handoff/SA-361-lead.md
規格: /home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md 第 5 項
條文: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-396-mcp-headers-helper.md

git log --oneline main..HEAD:
1c2fbc360d SA-361 Commit 1: headersHelper 欄位、來源標記與執行器
9d95993781 SA-361: Commit 1 回覆寫入 handoff

改了哪些檔與原因:
- crates/oh-my-moda-config/src/mcp_source.rs (新): McpSource 枚舉（User/Local/Project/Flag/Agent/Plugin）
- crates/oh-my-moda-config/src/mcp.rs: McpServerEntry 加 headers_helper 欄位；McpServer 加 source 欄位與 source() 存取；inline() 標記 Agent 來源；from_str 標記 Flag 來源
- crates/oh-my-moda-config/src/mcp/plugin.rs: from_plugin 標記 Plugin 來源
- crates/oh-my-moda-config/src/lib.rs: 宣告 pub mod mcp_source
- crates/oh-my-moda-config/src/mcp/plugin/tests.rs: 呼叫站補 McpSource::User
- crates/oh-my-moda-cli/src/commands/mcp/config.rs: McpServerConfig 加 headers_helper 欄位
- crates/oh-my-moda-cli/src/commands/mcp/config/entry_format.rs: StoredEntry 加 headers_helper 欄位
- crates/oh-my-moda-cli/src/commands/mcp/session_load.rs: to_entry 傳遞 headers_helper；load_scoped 依 scope 標記 User/Local/Project 來源
- crates/oh-my-moda-cli/src/commands/mcp/health.rs: check() 接受 McpSource 參數傳入 McpServer::new
- crates/oh-my-moda-cli/src/commands/mcp/get.rs、list.rs: 依 scope 傳入對應 McpSource 給 health::check
- crates/oh-my-moda-mcp/src/lib.rs: 宣告 headers_helper 模組
- crates/oh-my-moda-mcp/src/headers_helper.rs (新): headersHelper 執行器（sh -c、stdin null、process_group(0)、10 秒 killpg、64 KB 上限、stderr 捨棄）＋ merge_headers（不分大小寫同名覆寫、保留字標頭不覆寫）
- crates/oh-my-moda-mcp/src/headers_helper/tests.rs (新): 12 單元測試（全部通過）
- crates/oh-my-moda-mcp/tests/it/d087_ws.rs: 補 McpSource::Flag 參數
- handoff/SA-361-lead.md: 寫入 Commit 1 回覆（驗證輸出、前置條件狀態、請求）

驗收條件 (Commit 1 範圍):
- McpServerEntry 接受 headers_helper 字串欄位（非字串/空字串由 serde 忽略，警告留待 Commit 2）
- McpServer.source() 正確回傳各來源：User/Local/Project/Flag/Agent/Plugin
- headersHelper 執行器：sh -c 執行、stdin 關閉、10 秒逾時 killpg 整個行程群組、stdout 上限 64 KB、stderr 捨棄
- merge_headers：同名標頭以 helper 為準（不分大小寫）；Host/Content-Length/Transfer-Encoding/Connection/Accept/Content-Type/mcp-session-id/mcp-protocol-version/mcp-method/mcp-name/mcp-param-* 不被覆寫
- 單元測試 12 通過；module_lint MODULE-LINT OK；cargo check 三 crate 通過；cargo test config 1351 通過

尚未做 (Commit 2): 合併到 HttpConnection/WsConnection 標頭；每次連線/重連重跑 helper；401/403 重跑＋重送；health.rs 5+10 秒；mcp list/get 未執行時 stderr 警告；核准畫面顯示 helper 命令原文；整合測試 sa361_mcp_headers_helper.rs 覆蓋 12 條 AC。

前置條件:
- SA-384 (cc27c31917e1) 已是 HEAD 祖先：滿足。
- SA-416 (PR #1209，同改 MCP ws.rs/http.rs/連線參數): 仍 OPEN，未合入；Commit 2 派前需確認。

本次只開 Commit 1 的 task PR，Commit 2 接續 lead 審查後開立。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
