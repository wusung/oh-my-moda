**Task ID:** PR-793-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #793（分支 `pr/review-reuse`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 8383487475b24404664f4599a2314b82c208138e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-793/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-793/PR.diff | 284／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-793/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-793/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-793/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8383487475b24404664f4599a2314b82c208138e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-793-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 8383487475b24404664f4599a2314b82c208138e
**Review：** FAIL

- scripts/tests/test_review_reuse.py｜實作缺陷｜test_non_main_merge_re_reviewed 的 M 未以舊 head 為親代，於②（舊 head 非新 head 祖先）即拒絕，未走到 _merge_ok 的「親代須恰有一個在 origin/main 上」檢查；拿掉該檢查測試仍會通過，違反檔頭「拿掉該檢查時對應測試要失敗」的約定。
- scripts/tests/test_review_reuse.py｜實作缺陷｜test_force_push_rewrite_re_reviewed 註解寫 m1 = origin/main~1，實際 origin/main~1 是 base，註解與實作不符。
- .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜第 74 行仍只記 review-start.sh 最後一行為 REVIEW STARTED／SKIP，未列新增的 REVIEW REUSED 輸出；scripts/py/review_reuse.py 亦未登錄，未同步更新 reference。

其餘核對通過：merge-tree 三道檢查（親代計數、衝突、tree 相等）、FAIL 不沿用、附帶條件檢查、fetch 與查詢失敗的 fail-closed 分支實作正確；checks.md 所列 scripts/py/review_start.py:45 的 moda-master-key 命中的是既有秘密掃描規則字串 master_key，不是憑證，且不在本 PR diff 內。沿用路徑不更新 .review-started，依 review_next.py 的說明，下一張會在 120 秒寬限內判為 RUNNING，屬延遲而非正確性問題，不列為缺陷。
