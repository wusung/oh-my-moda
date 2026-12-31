**Task ID:** D-087
**PR:** #1068 https://github.com/wusung/oh-my-moda/pull/1068
**分支：** D-087-swe-20262739
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-087-swe-20262739
**Head：** bc950a6b2f555235e4e8bc905248e5df1fc3fa4b
**標題：** MCP 支援 WebSocket (ws) 傳輸（配置層＋連線層實作）
**開立：** task_pr.py 2026-12-31 11:55:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：D-087
分支：D-087-swe-20262739
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-087-swe-20262739/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-087-swe-20262739.md

git log --oneline main..HEAD：
bc950a6b2 D-087: 實作 MCP WebSocket (ws) 連線層（reqwest 升級＋tokio-tungstenite）
0c1670479 D-087: 支援 MCP WebSocket (ws) 傳輸（配置層＋CLI，連線為 stub）

改了哪些檔與原因：
- crates/oh-my-moda-config/src/mcp_transport.rs (+tests)：McpTransport 新增 Ws 變種；resolve 接受 "ws"（拒絕 "websocket"/"wss" 型別，wss:// 僅為網址）；is_remote() 為 true；as_str() 寫入 "ws"。
- crates/oh-my-moda-mcp/src/ws.rs（新）：WsConnection，用 reqwest 做 HTTP 升級（ws→http、wss→https）取得 upgraded socket，交給 tokio-tungstenite；完成 initialize→notifications/initialized handshake；文字 JSON-RPC frame 收發、ping/pong、斷線即失敗所有等待請求、不自動重連（已寫進使用說明）；錯誤訊息不洩漏標頭金鑰與網址帳密。
- crates/oh-my-moda-mcp/src/transport.rs：Transport 加 Ws 分支，WebSocket 連線由 WsConnection 處理；所有 match 手臂通線。
- crates/oh-my-moda-mcp/src/reader.rs：抽出 handle_frame 共用函式，stdio 與 ws 的 frame 分派（伺服器請求/通知/回應）行為不變。
- crates/oh-my-moda-mcp/src/lib.rs：註冊 ws 模組，文件更新為三種傳輸。
- crates/oh-my-moda-mcp/Cargo.toml：新增 tokio-tungstenite（default-features=false, handshake）、futures-util、sha-1、base64。
- crates/oh-my-moda-cli/src/commands/mcp/add.rs：移除 D-053 websocket::reject 過渡拒絕（刪 add/websocket.rs），parse_transport 接受 ws。
- crates/oh-my-moda-cli/src/commands/mcp/add_json.rs：resolve_transport 接受 type: ws，拒絕 websocket/wss 型別；寫入 transport=ws。
- crates/oh-my-moda-cli/src/commands/mcp/config.rs：parse_transport 接受 ws，拒絕 websocket/wss 型別。
- crates/oh-my-moda-cli/src/commands/mcp/health.rs：Ws 與 Http|Stdio 走同一條實際連線檢查（刪除 stub 訊息）。
- crates/oh-my-moda-cli/src/commands/mcp/mod.rs：mcp add --transport 說明改為 stdio|sse|http|ws。
- crates/oh-my-moda-cli/src/args/tests.rs：新增 -s user 與 --scope user 等價測試（add/add-json/remove/add-from-claude-desktop）。
- crates/oh-my-moda-cli/src/commands/mcp/add_json/tests.rs、config/tests.rs、health/tests.rs、crates/oh-my-moda-config/src/mcp_transport/tests.rs：對應單元測試。
- crates/oh-my-moda-mcp/tests/it/d087_ws.rs（新）：本機 ws stub 伺服器整合測試（握手成功、列工具、呼叫工具並核對結果、stub 收到自訂標頭與子協定 mcp、呼叫途中斷線即失敗、非 101、錯誤 Sec-WebSocket-Accept、http:// 網址、initialize 不回覆在 MCP_TIMEOUT 內失敗、錯誤訊息不含標頭金鑰）。
- crates/oh-my-moda-mcp/tests/it/main.rs：依字母序登記 d087_ws。
- docs/notes/swe/D-087.md（新）：做法、測試結果、行為變。

驗收條件：
- oh-my-moda-config / oh-my-moda-mcp / oh-my-moda-cli cargo check --tests 均 QUICK PASS local。
- module_lint.py：MODULE-LINT OK，baseline 未調高。
- GitHub quick_test.py test oh-my-moda-mcp d087（run 52896637760）：5 passed；2 failed（ws_handshake_list_tools_call_tool、ws_call_tool_drop_on_call_fails_immediately；見交接單尾，等 lead 修正檔）。
- --lib 單元測試（config/mcp_transport/add_json/args/health）尚未跑（lead 指示停下，待修正檔備好後補跑）。
- 健檢、session 載入、工具呼叫皆可走 ws 傳輸；add-json/.mcp.json 接受 "type":"ws"；D-053 過渡拒絕已移除。

**暫緩合併：** 連線層有缺陷且 2 項測試失敗，lead 正在做修正檔；修正檔套用並重推後由 lead 解除。
