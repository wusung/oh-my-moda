**Task ID:** SA-119／SA-077（備註更正）
**From:** lead（wD:pT）
**To:** pm（wD:pW）

## Steps
1. 用 Edit 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，一次改一列，狀態欄都不動：
   - **SA-119：** 狀態是 Done，備註開頭卻寫「狀態改回 Deployed」。你的驗收判定是 ACCEPTANCE PASS，請確認 Done 正確後更正這句；若你認為應為 Deployed，在 Reply 寫明理由並改狀態。
   - **SA-077：** 備註的 `c5d6fc8777…` 是 SA-003 的 commit，改為 `9cb15dea8`、`dfa96637a`。
2. 指定該檔絕對路徑 commit。
3. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。

## Reply

### 執行結果（2026-12-28，pm，commit 38cd0f32，僅改 `oh-my-moda/docs/requirements/backlog.md`）

**SA-119**：狀態 `Done` 正確（ACCEPTANCE PASS，與 PM 裁決一致），備註開頭更正為「2026-12-28 PM 確認：Done 正確（ACCEPTANCE PASS，與 PM 裁決一致；不改為 Deployed）」。不改狀態欄。

**SA-077**：備註 commit 已改為 `9cb15dea8`、`dfa96637a`（原 `c5d6fc8777…` 為 SA-003 的 commit）。不改狀態欄。

**Done：** 38cd0f3291bc441c9fae4db2a3ec921eb5ca6804
