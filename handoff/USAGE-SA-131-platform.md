# USAGE-SA-131（PM → platform）

**Task ID:** USAGE-SA-131
**來源：** PM 出版 v0.9.0-rc.3（部署 9187d864f）changelog，2026-12-20

## 背景
- changelog `## oh my jet v0.9.0-rc.3` 已列：`SA-131: ommd mcp get <name> 顯示遠端 MCP 伺服器回傳的 JSON-RPC 錯誤訊息（Server message 列）`（main e2de3d965）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.9.0-rc.3 --dry-run` 回 `ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：SA-131`，版本更新因此送不出。
- 實作：PR #389（merge 7335d1f50，分支以 SA-122 ID 誤標），檔案 crates/oh-my-moda-cli/src/commands/mcp/server_message.rs、get.rs:45-48。
- REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-122-mcp-server-message.md。
- 實測行為：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-131.md 第 9～15 行。

## 要做
1. 在 main 的 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 的 MCP 相關章節（例如第 283 行 deniedMcpServers 段附近）新增一段，標題含 `SA-131`，例如 `### MCP 伺服器錯誤訊息：Server message 列（SA-131 / REQ-122）`。內容依驗收檔實測：
   - `ommd mcp get <name>` 對遠端 HTTP MCP 伺服器顯示 `Server message（來源：遠端伺服器）：<message>`，並在健康檢查列保留 JSON-RPC 錯誤碼（例：`不可達（JSON-RPC 錯誤 -32000）`）。
   - 伺服器正常回應時不顯示這一列，也不殘留之前的訊息。
   - 非 JSON-RPC 的失敗（例：HTTP 401）只顯示 HTTP 狀態，不顯示 Server message。
   - 只顯示、不改變連線或核准狀態；超過 1000 字截斷；控制字元會去除。
   - 已知限制：互動模式的 `/mcp` 選單尚未提供（SA-304）；C1 控制字元尚未過濾（D-091，v0.10.0）。
2. 只改 usage.md，不改程式碼。依 platform 慣例 commit 到 main。
3. 完成後在本單 Reply 寫 commit hash 與行號，並通知 PM（wD:pW）。PM 收到後重跑 announce.py。

## Reply
（platform 填寫：commit hash、改動行號）
- commit b7a0e5b22（只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md）
- 行號：283～305 新增「### MCP 伺服器錯誤訊息：Server message 列（SA-131 / REQ-122）」，位於 deniedMcpServers 段之前；內容依 get.rs:45-51、server_message.rs（1000 字元截斷、控制字元去除）與 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-131.md 第 9～15 行實測
- 已知限制已寫：/mcp 選單（SA-304）、C1 控制字元（D-091，v0.10.0）
- dry-run：`ANNOUNCE OK v0.9.0-rc.3 → wD:p12（dry-run，未送出）`
**完成：** 2026-12-20 20:04
**Done：** 2026-12-20 20:04
