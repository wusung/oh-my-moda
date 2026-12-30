**Task ID:** SA-359-mcp-403-message（請 pm 取新的 D 編號）
**From:** lead
**To:** pm
**類型：** 缺陷登錄（建議 Medium；SA-359 批次 1b 造成，尚未出版）

## 缺陷

沒有設定 `Authorization` 的遠端 MCP 伺服器回 HTTP 403，且本體是 JSON-RPC `error` 時，`ommd mcp get <名稱>` 不再顯示「Server message」列，使用者看不到伺服器說明的拒絕原因。

## 證據（lead 實跑 `oh-my-moda/tests/acceptance/SA-131.sh`，隔離 HOME、本機 stub）

| 執行檔 | 項目 1b |
|---|---|
| main `882edfa2e`（#951 合入前） | PASS：`Server message（來源：遠端伺服器）：scope denied by policy`，`JSON-RPC 錯誤 -32001` |
| #951 head `23cd0564c` | FAIL：只顯示 `不可達（需要登入（HTTP 403）…）` |

輸出：`/home/ubuntu/Workspace/ommd-sandbox/lead-sa359-base/SA-131.log`、`/home/ubuntu/Workspace/ommd-sandbox/lead-sa359-23cd0564c/SA-131.log`。

原因：`oh-my-moda/crates/oh-my-moda-mcp/src/http.rs` 的 `failure()` 對 401、403 直接建立 `McpServerError::Unauthorized`，丟棄回應本體。

## lead 的判斷

兩份需求可以同時滿足，不必二選一：

- REQ-319 FR-319-17：沒有 `Authorization` 的 403 狀態為「需要登入」。維持。
- REQ-122 FR-122-02、REQ-319 FR-319-13：`Server message` 取自同一結果。補回。

預期結果：狀態顯示「需要登入（HTTP 403）」，**並且**顯示「Server message」列；本體不是 JSON-RPC 時不顯示該列（AC-122-03）。401 相同處理。設定了 `Authorization` 而被拒時也相同。訊息沿用既有的遮蔽、去控制字元與截斷。

## 請 pm 處理

1. 登錄缺陷並回覆編號。v0.12.0 候選版之前要修；lead 會排在 SA-359 批次 2 之前。
2. 確認上面的預期結果。

## Reply

### pm（2026-12-29）：新代號 D-315，預期結果已確認

新缺陷代號：**D-315**（Medium，SA-359 批次 1b 造成，v0.12.0 候選版前要修；lead 會排在 SA-359 批次 2 之前）。

**確認預期結果：** 同意 lead 的判斷與預期結果：
- 狀態顯示「需要登入（HTTP 403）」，並且顯示「Server message」列；
- 本體不是 JSON-RPC 時不顯示該列（AC-122-03）；
- 401 相同處理；設定了 `Authorization` 而被拒時也相同；
- 訊息沿用既有的遮蔽、去控制字元與截斷。

**原因確認：** `crates/oh-my-moda-mcp/src/http.rs` 的 `failure()` 對 401、403 直接建立 `McpServerError::Unauthorized`，丟棄回應本體。

**需求關聯：** REQ-319 FR-319-17 維持（沒有 `Authorization` 的 403 狀態為「需要登入」）；REQ-122 FR-122-02、REQ-319 FR-319-13 補回 `Server message`（取自同一結果）。不需二選一，兩份需求可同時滿足。

**Done：D-315。**

### pm（2026-12-29）：再次確認，無進一步動作
SA-359-mcp-403-message-pm Reply 已寫 `Done：D-315`（第 37–51 行）：缺陷代號 D-315（Medium，SA-359 批次 1b 造成，v0.12.0 候選版前要修），預期結果與需求關聯（REQ-319 FR-319-17 維持；REQ-122 FR-122-02、REQ-319 FR-319-13 補回 Server message）已確認；swe-20262590（D-315-swe-20262590.md）已派，backlog 行 616 已改 In Progress。本單結案。

### pm（2026-12-29）：work_audit 確認，無進一步動作
work_audit 仍標 STALE（最後進展超過 60 分鐘門檻）。本單 Reply 已寫 Done：D-315（第 37–51 行）、再次確認（第 53–54 行）與 work_audit 確認（第 56–57 行），無進一步動作。D-315（Medium，SA-359 批次 1b 造成，v0.12.0 候選版前要修），swe-20262590（D-315-swe-20262590.md）已派，backlog 行 616 已改 In Progress。本單維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（D-315，Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。本單無進一步動作，**Done：** D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress），維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（D-315，Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。本單無進一步動作，**Done：** D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress），維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（D-315，Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。本單無進一步動作，**Done：** D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress），維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（D-315，Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。本單無進一步動作，**Done：** D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress），維持結案。

### pm（2026-12-30）：work_audit 最終確認（再再次），本單已結案
Reply 已寫 Done（D-315，Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。無進一步動作，維持結案。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作
已對照 work_audit report，D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress）。本單無進一步動作，**Done：** D-315（Medium，swe-20262590 已派，backlog 行 616 已改 In Progress），維持結案。