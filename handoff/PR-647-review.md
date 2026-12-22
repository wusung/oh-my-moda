**Task ID:** PR-647-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #647（分支 `pr/ci-baseline-window`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f6a474823cf2cf04b8cad79458dacb8dbb3c8879
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/PR.diff | 345／13 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f6a474823cf2cf04b8cad79458dacb8dbb3c8879`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-647-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f6a474823cf2cf04b8cad79458dacb8dbb3c8879
**Review：** FAIL

- scripts/ci-result.sh｜實作缺陷｜基準查詢由 `ghq bl api …` 改為 `if bl=$(python3 -I scripts/py/ci_baseline.py …)` 後，失敗時沒有累計 GHFAIL（原本由 ghq 加 1、滿 3 次即 `CI ERROR gh 連續 3 次失敗` exit 3）。現在走 else 的 `wait_or "gh 查詢失敗（基準）"`，此時 GHFAIL 等於 f0，wait_or 判為「這一輪 gh 都成功」並歸零，所以基準階段 gh 持續失敗（或 ci_baseline.py 本身持續 exit 非 0）永遠不會 ERROR，只會等到 --timeout 用完回 `CI PENDING`（exit 2）。影響：platform 批次用 `--timeout 540`，PENDING 就重跑，會空等到累計上限 120 分鐘，而不是 3 次後報錯。這與檔頭「gh 查詢連續失敗 3 次才 CI ERROR」及 scripts.md 同一句不符，屬於刪掉既有行為。修正：該 else 分支累計 GHFAIL，滿 3 次印 CI ERROR（不可用「無基準：」開頭，以免 pr-land.sh 判 FAIL 並快取）exit 3；並在 ci-result-test.sh 補「基準查詢連續失敗 3 次 → CI ERROR」「失敗 2 次後恢復 → 正常判定」兩項（現有第 10、10b 段只測目標 run 的查詢）。

其餘核對：分頁搜尋、祖先判定、未完成就等、只改文件略過、pr-land.sh 對「CI ERROR 無基準：」改判 FAIL 並快取，讀碼邏輯與 commit 宣稱一致；reference 已同步更新；未見繞過防護、憑證外洩、無關改動或暫存檔。以上為靜態審查，未執行測試。

附註（不列為本次 FAIL 原因）：scripts/py/pr_merge.py 的 task_ci 對 exit 3 一律回「CI 查詢暫時失敗」WAIT，task／fix PR 遇到「無基準：」仍會每輪重試、不會退回。這是既有行為，本 PR 的文件也只宣稱 pr-land.sh 改判；是否一併處理由 coordinator 決定。
