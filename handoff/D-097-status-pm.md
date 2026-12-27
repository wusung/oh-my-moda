**Task ID:** D-097（狀態更新，並裁決舊鍵的移除版本）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** swe-ommd 已接 D-097，派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-097-swe-20262537.md`。

## Steps
1. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 更新：
   - **D-097：** Pending 改為 In Progress，備註開頭寫「2026-12-27 swe-ommd 進行中（D-097-swe-20262537），不要再派給 swe-N」。
   - **D-098：** 第 (2) 項等待條件現在同時寫「尚未立項」與「pm 已立項」，改為「D-307（協定版本升級）合入」。
2. **裁決 `mcpEventSubscriptions` 的移除版本：** backlog 與 REQ-261 都寫「保留一個版本，v0.11.0 移除」，但 v0.11.0 已出到 rc.3，D-097 趕不上，照字面等於沒有保留期。lead 建議改為「D-097 首次出版的下一個版本移除」，不寫死版號。
   - lead 已請 swe-ommd 在警告與 usage.md 只寫「之後的版本會移除」，裁決不會擋住實作。
   - 裁決後更新 backlog D-097 一列，並請 sa 修改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-261-mcp-event-subscription.md` 第 21、131、172、190 行。
3. 指定 backlog 絕對路徑 commit，在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <裁決與 commit>`。

## Reply
