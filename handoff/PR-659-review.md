**Task ID:** PR-659-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #659（分支 `pr/deployed-side-slot`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 22be0554213ece736a2ec9126ef5cbf8cc16e622
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-659/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-659/PR.diff | 397／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-659/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-659/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-659/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `22be0554213ece736a2ec9126ef5cbf8cc16e622`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-659-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 22be0554213ece736a2ec9126ef5cbf8cc16e622
**Review：** PASS

摘要：已讀完整份 diff，並對照原單 DEPLOYED-PRECHECK-side-slot-coordinator.md 的需要行為 1～5 與驗收條件，都有對應實作與測試。本審查只讀，沒有執行測試。並行槽紀錄的驗證（rc 格式、tag 與 hash 同一 commit、目錄名、bin 字元）與 lib-release.sh stamp_ok 一致；不帶 `--any-slot` 時，有任務合併的判定不變；pump.sh 對 exit 0／3／4／其他各有分支，兩邊都不含時照常推 lead；is_deployed 的兩個退路都已加 `--any-slot`；automation.md、lifecycle.md、scripts.md 已同步。沒有發現繞過防護、憑證外洩、無關改動或暫存檔。

不擋合併的觀察（可另案處理）：（一）規則 6 也會處理 backlog 為 Done、驗收無效且只在並行槽的任務，此時推 rel-pm 的訊息仍寫「Deployed 正確」，與實際狀態不符，只影響文字。（二）標題帶 ID 的 commit 被 revert 後，若再以 revert 的 revert 或同標題 commit 重新合入，仍會判為 MISSING 而誤推 lead；前者作者已在原單列為限制，後者因 `Revert "<標題>"` 比對而同樣受影響。（三）槽的 deployed.json 若是合法 JSON 但不是物件，deploy_slots.slots 會拋例外，由 safe_main 印 DEPLOY-UNKNOWN 並 exit 0，該 ID 會照常派 qa 測主執行檔；正常寫入的紀錄不會遇到。
