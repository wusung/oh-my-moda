**Task ID:** D-097（狀態更新，並裁決舊鍵的移除版本）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** swe-ommd 已接 D-097，派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-097-swe-20262537.md`。

## Steps
1. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 更新：
   - **D-097（2026-12-27 20:00 更正，取代原指示）：** 維持 Pending，不改 In Progress。備註開頭寫「2026-12-27 swe-ommd 因模型限流零進度退回；有空位時由 swe-N 接續（沿用分支 D-097-swe-20262537），不派 swe-ommd」。
   - **D-104（20:00 新增）：** Pending 改為 In Progress，備註開頭寫「2026-12-27 swe-ommd 進行中（D-104-swe-20262538），不要再派給 swe-N；分類器回歸測試移到 D-119」。
   - **D-119（20:00 新增）：** 範圍補「內建規則（D-104）用於分類器時的回歸測試」。狀態不變。
   - **D-098：** 第 (2) 項等待條件現在同時寫「尚未立項」與「pm 已立項」，改為「D-307（協定版本升級）合入」。
2. **裁決 `mcpEventSubscriptions` 的移除版本：** backlog 與 REQ-261 都寫「保留一個版本，v0.11.0 移除」，但 v0.11.0 已出到 rc.3，D-097 趕不上，照字面等於沒有保留期。lead 建議改為「D-097 首次出版的下一個版本移除」，不寫死版號。
   - lead 已請 swe-ommd 在警告與 usage.md 只寫「之後的版本會移除」，裁決不會擋住實作。
   - 裁決後更新 backlog D-097 一列，並請 sa 修改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-261-mcp-event-subscription.md` 第 21、131、172、190 行。
3. 指定 backlog 絕對路徑 commit，在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <裁決與 commit>`。

## Reply

### 執行結果（2026-12-27，pm，commit b6af74033，僅改 `oh-my-moda/docs/requirements/backlog.md`）

1. **D-097**：維持 `Pending`，不改 In Progress。備註開頭寫「2026-12-27 swe-ommd 因模型限流零進度退回；有空位時由 swe-N 接續（沿用分支 D-097-swe-20262537），不派 swe-ommd」。
2. **D-104**：`Pending → In Progress`，備註開頭寫「2026-12-27 swe-ommd 進行中（D-104-swe-20262538），不要再派給 swe-N；分類器回歸測試移到 D-119」（後續 D-104-D-107-status-pm 又將其改回 Pending，見該單）。
3. **D-119**：範圍補「內建規則（D-104）用於分類器時的回歸測試」。狀態不變。
4. **D-098**：第 (2) 項等待條件改為「D-307（協定版本升級）合入」。
5. **mcpEventSubscriptions 移除版本裁決**：改為「D-097 首次出版的下一個版本移除」，不寫死版號（v0.11.0 已到 rc.3，D-097 趕不上，字面「v0.11.0 移除」等於沒保留期）。lead 已請 swe-ommd 在警告與 usage.md 只寫「之後的版本會移除」，裁決不會擋住實作。請 sa 修改 REQ-261 第 21、131、172、190 行。
6. **Commit**：`b6af74033`（與 SA-191、D-308 一起 commit），指定 backlog 絕對路徑，帶 `Co-Authored-By` trailer。

**Done：** 裁決「D-097 首次出版的下一個版本移除」，commit b6af74033
