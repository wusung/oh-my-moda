**Task ID:** PR-714-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #714（分支 `pr/pump-3e-negated`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** c4c4e90fd79d1d75072a5cb3298d364cf1a03230
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/PR.diff | 173／10 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-714/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c4c4e90fd79d1d75072a5cb3298d364cf1a03230`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-714-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c4c4e90fd79d1d75072a5cb3298d364cf1a03230
**Review：** FAIL
- .claude/skills/oh-my-moda-workflow/reference/roles.md｜實作缺陷｜前次退回（head 04a09ab9a）的第 1 項未修：本 head 的 diff 沒有改這個檔，main 現況也沒有補。lib-roles.sh 規則 3e 註解寫明規則正本是 roles.md lead 一節「出版阻斷單搶佔 swe 名額」（第 62 行）；該節規定出版阻斷單「不得因名額已滿而等待」，「不得搶佔」只列出版阻斷單與已交合併單的 swe。本 PR 新增第三種不搶佔對象（開放線正式版條件，swe_slots 第 7 欄 2），名額全被這類任務佔滿時，blocker_idle_msg 要 lead 等「名額一釋出立即派」，與正本衝突。請在該節補上這個例外，並寫明名額全為正式版條件任務時如何處理（等待，或由 lead 裁決）。
- scripts/py/review_prio.py｜實作缺陷｜前次退回的第 2 項未修：本 head 的 diff 沒有改這個檔，main 現況第 25 行仍是舊字樣的複本，第 58 行直接用它比對。本 PR 刪除 lib-roles.sh 的 BLOCKER_REF_RE 後，第 12 行 docstring「同 lib-roles.sh BLOCKER_REF_RE」指向不存在的變數；派給 swe 且寫「不擋出版」的單，規則 3e 不算出版阻斷，審查佇列仍算擋出版而讓它的 PR 插隊，automation.md 規則 10b-pr 所寫「規則 3e 的出版阻斷字樣」也不再成立。請改為呼叫 blocker_ref.refs_blocker，並在 scripts/tests/test_review_next.py 補否定寫法案例。

退回單 handoff/PR-714-review-fail-coordinator.md 的 Reply 仍是空白，沒有不修的理由；本 head 的 commit 清單只有前次已審的 04a09ab9a。其餘核對：否定片語先刪除再比對、肯定與否定並存仍命中、正式版條件的否定寫法與已出版判定、preempt_pick 只選第 7 欄 0，邏輯與 commit 宣稱一致；automation.md 規則 3e 與 scripts.md 已同步；未發現繞過防護、憑證外洩、無關改動或備份檔。本審查只讀，沒有執行測試。
