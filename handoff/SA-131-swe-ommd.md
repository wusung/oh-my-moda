# SA-131-swe-ommd 交接單（試跑）

## 任務
SA-131：/mcp Server message 列（REQ-122）

## REQ 路徑
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-122-mcp-server-message.md

## 驗收條件
- AC-122-01：以測試用 HTTP MCP 伺服器在 initialize 回應 JSON-RPC error，/mcp 該伺服器頁面顯示含 error message 的「Server message」列
- AC-122-02：伺服器正常回應 initialize 後，「Server message」列為空狀態（或不顯示）
- AC-122-03：伺服器以 HTTP 401（非 JSON-RPC 錯誤體）拒絕時，「Server message」列不顯示偽造的 JSON-RPC 訊息
- AC-122-04：伺服器回傳含控制字元的 message 時，終端機輸出不執行該控制序列
- AC-122-05：顯示「Server message」前後，伺服器連線狀態與核准狀態皆不變

## 依賴
REQ-005-mcp（遠端 HTTP MCP 連線與 JSON-RPC 交換）、REQ-066-mcp-subcommand（/mcp 伺服器頁面與互動）

## 規則（試跑：做到哪算哪）
- 只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-131-swe-ommd/oh-my-moda）
- cargo check 通過
- commit 到自己的分支（SA-131-swe-ommd）
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 與 Claude Code 行為不一致時以 Claude Code 為目標（產品原則）
