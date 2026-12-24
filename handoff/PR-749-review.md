**Task ID:** PR-749-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #749（分支 `pr/review-prio-lead-list`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 48e700a9d1408023d5c06dde84267eaa6e24c1ad
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-749/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-749/PR.diff | 192／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-749/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-749/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-749/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `48e700a9d1408023d5c06dde84267eaa6e24c1ad`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-749-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 48e700a9d1408023d5c06dde84267eaa6e24c1ad
**Review：** PASS

前次退回的兩項已修正：automation.md 規則 10b-pr 改為「擋出版 → lead 優先清單 → 一般」並寫明兩種插隊方式；review_prio.py 檔頭已刪「不另設清單」。前次的非阻擋項（scripts.md 的 `position` 說明、pr_pump.py 註解與 log 理由）也已同步。

程式邏輯靜態核對未發現阻擋合入的缺陷：排序鍵為（級、清單位置、開始等的時間、編號）；清單不存在、讀不到、空白或全錯行時等同舊排序；擋出版的 PR 不受清單影響；pr_pump worker、review_next、review_queue 都經 review_prio.order，傳入的 tuple 欄位相符；單一 review tab、head 核對與 600 秒節流未改動。未發現繞過防護、憑證、暫存檔或無關改動。本次只讀，未執行測試。

不影響判定、可後續處理：review_prio.py 的 `LEAD_TID_RE` 只接受短 Task ID（如 `D-200`）；`pr_lib.task_rid` 對 `SA-206-swe-ommd-task-mismatch-defect-swe-20261291` 這類分支回傳長 ID，把長 ID 寫進清單會被當成格式不符而略過，寫 `SA-206` 也比不中。這類任務目前要改填 PR 編號，建議放寬格式或在 scripts.md 註明。pr_pump.py 檔頭第 17 行仍寫「多張等 review 時等最久者先審」，未提擋出版與 lead 清單。
