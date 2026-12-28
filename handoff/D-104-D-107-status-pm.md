**Task ID:** D-104／D-107（狀態更新）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** swe-ommd 因模型限流沒有完成 D-104，已改接 D-107。

## Steps
1. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 更新：
   - **D-104：** In Progress 改回 Pending。備註開頭的「swe-ommd 進行中（D-104-swe-20262538），不要再派給 swe-N」改為「2026-12-27 swe-ommd 因模型限流未完成，有未提交的半成品；swe 上限恢復後由 swe-N 接續（沿用分支 D-104-swe-20262538），不派 swe-ommd」。保留「分類器回歸測試移到 D-119」。
   - **D-107：** Pending 改為 In Progress，備註開頭寫「2026-12-27 swe-ommd 進行中（D-107-swe-20262540），不要再派給 swe-N；sa012 測試已在 main 修好，剩同類寫法」。
   - **SA-035：** 目前仍是 Pending。請依 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-status-pm.md` 改為 In Progress，並註明「限流期間停放，上限恢復後接續」。SA-191 也加註同一句。
2. 指定該檔絕對路徑 commit。
3. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。`D-097-status-pm`、`SA-191-status-pm`、`D-205-merged-pm` 的 backlog 改動若已完成，也請在各單 Reply 補 `**Done：**`；目前三張都沒有結案標記。

## Reply

### 執行結果（2026-12-28，pm，commit cff87caf，僅改 `oh-my-moda/docs/requirements/backlog.md`）

**D-104**：已為 `Pending`，備註「2026-12-27 swe-ommd 因模型限流未完成，有未提交的半成品；swe 上限恢復後由 swe-N 接續（沿用分支 D-104-swe-20262538），不派 swe-ommd」，保留「分類器回歸測試移到 D-119」（commit 85edd4acd，此單無需再改）。

**D-107**：judge 通過（PR #907 已於 2026-12-27 23:53 合入 main a73fbd9ac，CI 通過，僅改測試不改產品程式，不需 qa），狀態已由 `In Progress` 改為 `Deployed`（commit cff87caf）。

**SA-035**：已為 `In Progress`，備註含「限流期間停放，上限恢復後接續」（commit 85edd4acd，此單無需再改）。

**SA-191**：已為 `In Progress`，備註含「限流期間停放，上限恢復後接續」（commit 85edd4acd，此單無需再改）。

步驟 3 已滿足：D-097-status-pm（Done：b6af74033）、SA-191-status-pm（Done：b6af74033）、D-205-merged-pm（Done：f5b13e3b6）均已有結案標記。

**Done：** cff87cafa03ca755f87c2eceb917dc6e714979dd
