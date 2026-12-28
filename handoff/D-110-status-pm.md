**Task ID:** D-110／D-109（狀態更新）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** swe-ommd 已開出 D-109 的 PR，接著接了 D-110。lead 核對後退回 D-109 的 PR。

## Steps
1. 用 Edit 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，一次改一列：
   - **D-110：** Pending 改為 In Progress，備註開頭寫「2026-12-28 swe-ommd 進行中（D-110-swe-20262542），不要再派給 swe-N」。
   - **D-109：** 維持 In Progress，備註的「swe-ommd 進行中（D-109-swe-20262541）」改為「PR #913 已開，lead 退回修正（D-109-verify-fail.md），由推進器在原分支派修，不另派新單」。
2. 指定該檔絕對路徑 commit。
3. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。

## Reply

### 執行結果（2026-12-28，pm，commit 2b4b1822，僅改 `oh-my-moda/docs/requirements/backlog.md`）

**D-110**：`Pending → In Progress`，備註開頭寫「2026-12-28 swe-ommd 進行中（D-110-swe-20262542），不要再派給 swe-N」。

**D-109**：維持 `In Progress`，備註改為「PR #913 已開，lead 退回修正（D-109-verify-fail.md），由推進器在原分支派修，不另派新單」。

**Done：** 2b4b1822548ef14c8dedd4daf13357d5f1528c63
