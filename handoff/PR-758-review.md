**Task ID:** PR-758-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #758（分支 `pr/pump-merge-batch`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** abbc5566fa4dc4f6907c262bc58088f49ae2a29d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-758/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-758/PR.diff | 63／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-758/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-758/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-758/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `abbc5566fa4dc4f6907c262bc58088f49ae2a29d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-758-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** abbc5566fa4dc4f6907c262bc58088f49ae2a29d
**Review：** PASS

摘要：靜態審查（只讀，未執行測試）。改動符合 commit 宣稱：scan 把本輪全部 APPROVED 的 PR 合成一則推 platform，擋出版的先、同級依編號；清單或 head 變了 key 就變；head 已在 origin/main 或本機 main 的列不列，查不到 commit 時照列，不會漏推。合併閘門仍全在 pr-merge.sh，訊息保留「不要直接 gh pr merge」，沒有繞過防護。scripts 內沒有其他程式依賴舊 key `pr-merge-<n>-<head12>`；automation.md、lifecycle.md、scripts.md 與檔頭說明已同步，單元測試與 pr-flow-test 已更新。自動檢查的疑似憑證（test_pr_per_task.py:116）是既有的 Task ID 測試字串，誤判，且不在本 PR 改動內。

不擋合併的觀察：合併訊息改在逐列迴圈之後才加入，同一輪若有 `platform-taskfail-*` 通知，會先用掉 platform 該輪唯一一則推送，合併延到下一輪（原本依 PR 列順序交錯）。該通知同一 head 同一原因 1 小時一次，patrol.log 2026-12-24 只出現 1 次，影響小；日後可把合併訊息排在通知之前。
