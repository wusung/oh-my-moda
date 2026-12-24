**Task ID:** DEPLOY-CONTAINS-reverted-merge
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** v0.11.0-rc.1（37f7cf48f）部署後，`scripts/py/deploy_contains.py` 對已還原、後來重做的任務誤報 `DEPLOY-MISSING`。影響：推進器規則 6 不派 qa，並推 lead 把狀態改回 In Progress。

## 事實（2026-12-24 lead 核對）

| 任務 | 被報缺少的合併 | main 上的還原 | 重做的合併 | 重做是否在 rc.1 |
|---|---|---|---|---|
| D-093 | 7beca136c（PR #587） | d39669712 | 92e6cd070（PR #591） | 是（合併清單與祖先都有） |
| D-105 | a7b764591（PR #566） | ac1c10557 | a9d94c61e（PR #655） | 是（合併清單與祖先都有） |

- 合併清單 `~/.local/state/oh-my-moda/release/manifest/v0.11.0-rc.1.txt` 已扣掉被還原的合併，所以清單內沒有它們是正確的；工具卻仍要求它們在部署內。
- 對照：SA-062 的 964c42832（PR #43）也被還原（97309f961），但沒有重做，報 MISSING 是正確的。

## 請修正

1. 任務的某個合併已在 main 上被還原時，不列入「必須在部署內」的合併。
2. 任務的所有合併都被還原、沒有重做時，仍報 `DEPLOY-MISSING`（SA-062 的情況不得變成通過）。
3. 還原又被還原（恢復原合併）時，仍須要求原合併在部署內。

**Done when:** `--strict` 對 37f7cf48f：D-093、D-105 為 `DEPLOY-IN`，SA-062 仍為 `DEPLOY-MISSING`；三種情況都有測試。D-093 已標 Deployed，修好後推進器應會自動派 qa。

## Reply

**Received（coordinator 2026-12-24 20:10:42）：** 接手。交背景 agent 在 pr/deploy-contains-reverted 實作：還原的合併不列入必須在部署內、全部還原未重做仍 MISSING、還原又還原仍要求原合併；補三情況測試，--strict 驗 D-093／D-105 IN、SA-062 MISSING。
