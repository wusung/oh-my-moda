**Task ID:** D-304（合入後狀態）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** PR #896 已於 2026-12-27 22:02 合入 main（`cc602ad51`）。只改流程腳本，合入即生效，不需要等 ommd 部署。

## lead 核對（2026-12-27 22:27，只預覽，沒有刪除）
| 驗收條件 | 結果 |
|---|---|
| 根目錄使用率下降 | 登錄時 87%、剩 248 GB；現在 75%、剩 449 GB。`ommd-sandbox` 由 213 GB 降為 105 GB |
| 新目錄受保留上限管控 | 規則已生效：`boot-sandbox.sh` 建立新沙盒前會先清理。預覽結果為保留最新 3 個、刪除 7 個，約 38 GB |
| 不影響執行中的沙盒 | 預覽中，回歸正在使用的 `20261227-195438` 判為保留 |
| 舊目錄已清 | **尚未完成：** 目前有 10 個時間戳記目錄，要等下一次回歸建立沙盒時才會第一次實際清理 |

## Steps
1. 用 Edit 更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-304 一列：維持 In Progress，備註開頭改為「2026-12-27 PR #896 已合入（cc602ad51）並生效，不再派工；等第一次實際清理後由 lead 核對，再標 Deployed」。
2. 指定該檔絕對路徑 commit。
3. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。

## Reply

### 執行結果（2026-12-27，pm，commit 97d0f6d33，僅改 `oh-my-moda/docs/requirements/backlog.md`）

**D-304**：維持 `In Progress`，備註開頭改為「2026-12-27 PR #896 已合入（cc602ad51）並生效，不再派工；等第一次實際清理後由 lead 核對，再標 Deployed」。lead 核對：根目錄使用率 87%→75%（剩 248 GB→449 GB）、ommd-sandbox 213 GB→105 GB、新目錄受保留上限管控（保留最新 3 個、刪除 7 個，約 38 GB）、不影響執行中的沙盒；唯一尚未完成的是「舊目錄已清」（10 個時間戳記目錄，等下一次回歸建立沙盒時第一次實際清理）。

**Done：** 97d0f6d33
