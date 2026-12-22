**Task ID:** PR-384-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #384（分支 `pr/audit-merged-dispatch-done`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 52e92aa56a336d49c79700d4079fc348acc2b7a6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-384/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-384/PR.diff | 37／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-384/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-384/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-384/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `52e92aa56a336d49c79700d4079fc348acc2b7a6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-384-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 52e92aa56a336d49c79700d4079fc348acc2b7a6
**Review：** PASS

判定摘要：三檔改動（scripts.md、work_audit.py、test_work_audit.py）均已逐行讀完並與 repo 實況核對。record_branches() 從 handoff/* 與 handoff/archive/* 的 *-merge-platform.md 讀取分支欄；新增的分支對上判定（派工單檔名主幹 name[:-3] 與 Task ID 欄原文）正確捕獲 PARITY-swe-20261809（紀錄分支＝派工單檔名主幹）與 RELEASE-v0.7.0-swe-20261811-swe-20261816（紀錄分支＝Task ID 欄原文）兩例「PR 已合入、swe 派工單仍誤判 ORPHAN」；無相關紀錄時 rec_branches 為空集，既有行為不變，不影響其他現有測試。新增 test_record_matched_by_branch 覆蓋正負兩案；scripts.md 已同步更新測試說明與派工單判定註記。未發現正確性 bug、既有行為刪除、無關改動、憑證/憑證路徑外洩、備份暫存檔、衝突標記或防護繞過（hooks／git-guard／merge-guard／權限設定皆未碰觸）。PASS，可由 platform 以 merge commit 合併。
