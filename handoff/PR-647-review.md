**Task ID:** PR-647-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #647（分支 `pr/ci-baseline-window`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 27748fb2224a4c671284108112885a60a8f62306
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/PR.diff | 371／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-647/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `27748fb2224a4c671284108112885a60a8f62306`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-647-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 27748fb2224a4c671284108112885a60a8f62306
**Review：** PASS

摘要：依 diff 與主 tree 現行腳本靜態核對，未執行測試（本 tab 只有讀取權限）。改動達成兩個 commit 宣稱的目的。ci_baseline.py 往回分頁，回傳的 run 必為 merge-base 的祖先或本身，遇未完成的祖先 run 仍等待；只改文件的判定與 ci-changes.sh 相同，crates 內的 .md 與空差異照查 jobs；ci-result.sh 對回傳的 run 再以 run_state 驗一次。

錯誤處理：基準查詢失敗計入連續 3 次上限，訊息開頭不是「CI ERROR 無基準：」，不會被 pr-land.sh 或 pr_merge.py 誤判為永久失敗。無基準時 pr-land.sh 走 cfail（同一 head 快取、通知一次），task／fix PR 走 task_reject（同一 head 只寫一次 verify-fail），其他 CI ERROR 行為不變。

防護與文件：沒有放寬合併閘門、hooks 或權限，沒有憑證外洩、無關改動或暫存檔；lifecycle.md、scripts.md 已同步，新行為有對應測試。

不擋合併的備註：scripts/py/pr_merge.py 檔頭（scripts.md 稱為完整規格）的 CI 段未補「無基準 → 退回 swe」，建議下次改該檔時補上。
