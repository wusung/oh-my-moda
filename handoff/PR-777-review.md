**Task ID:** PR-777-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #777（分支 `pr/swe-close-guards`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** e99721978bd1940e70f62950cd9b629d56ee6c25
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-777/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-777/PR.diff | 174／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-777/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-777/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-777/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e99721978bd1940e70f62950cd9b629d56ee6c25`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-777-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e99721978bd1940e70f62950cd9b629d56ee6c25
**Review：** PASS

摘要：以靜態閱讀審查 PR.diff 全部內容，並對照主 tree 的 swe_close.py、swe_facts.py、pump.sh 規則 2／10、swe-fix-start.sh、verifyfail_route.py；本 tab 無執行工具，測試未實跑。

缺陷 4：decide 逾時改經 swe_close.py 核對背景工作與改派，延後沿用既有上限；關成（結束碼 0）才清計時檔、設 TABS_CHANGED、通知 coordinator，log 改由 swe_close.py 記，沒有遺失。

缺陷 5：holder 在取號與建 tab 之前執行，輸出含「已在修」，verifyfail_route.py 判 skip、不推 triage；holder 執行失敗時結束碼非 0，照舊派工。

缺陷 6：只引用判不出負責人文件的 prompt 會跳過；較新的 prompt 引用本人單據時仍以本人為準，有對照測試。

reference（automation.md、scripts.md）已同步；未見無關改動、繞過防護或憑證外洩。

不阻擋的觀察一：prompt 同時引用本人單據與別任務單據時，會視為改派到別任務（既有語意）。原本只造成有上限的延後，現在 holder 也採用，該 tab 開著且那則 prompt 仍在掃描範圍時，會略過別任務的修正派工，holder 本身沒有時間上限。日後若出現誤略過，可從這裡收斂。

不阻擋的觀察二：reassigned_task 只回傳第一個未完成的改派任務；同一 tab 先後被改派兩個都未完成的任務時，holder 只認得其中一個，另一個仍可能重複派工。
