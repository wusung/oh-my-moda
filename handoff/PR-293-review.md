**Task ID:** PR-293-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #293（分支 `pr/blocker-sealed-done`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 2625c4ae70d7cbdde654889b0aa13856532b75de
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-293/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-293/PR.diff | 273／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-293/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-293/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-293/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2625c4ae70d7cbdde654889b0aa13856532b75de`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-293-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2625c4ae70d7cbdde654889b0aa13856532b75de
**Review：** PASS

判定摘要：PR #293（head 2625c4ae…，pump 規則 3e）將「backport 出版阻斷單」納入已結判定：單上提到的 `<TaskID|sha12>-backport-v<X.Y.Z>` 分支，全部已封存且 `head＝分支 tip`（分支已刪除時以登記的 `head` 為準），或任一分支在 `handoff/`／`archive/` 另有建立時間較新的同分支派工單，即視為已結，停止 3e 催 lead／triage 與上報。實作由新增 `scripts/py/blocker_backport.py` 完成，`lib-roles.sh blk_closed` 在既有已結判定（合併單、main 程式碼 commit、backlog Done／Deployed、Reply 結案／不需修、候選版皆出版、阻斷單皆不需修）之後呼叫它；失敗或未提及 backport 分支時 exit 1，保守不誤判已結。reference 檔已同步更新（`automation.md` 規則 3e、`scripts.md` 新增 `blocker_backport.py` 角色行），測試以 `pump-blocker-test.sh` BP1～BP5（分支未登記／未封存／head＝tip／分支前進後恢復閒置／同分支較新派工單）與新增 `scripts/tests/test_blocker_backport.py` 單元測試覆蓋。靜態審閱未發現明顯正確性 bug、無關改動、繞過防護或憑證外洩；回傳值與介面與呼叫端 `lib-roles.sh` 一致。補充說明：`backport-register.sh`（登記檔寫入端）不在本 repo／本 PR，`blocker_backport.py` 僅讀取，未登記即不視為已結，不影響本 PR 判定。
