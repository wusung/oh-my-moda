**Task ID:** PR-758-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #758（分支 `pr/pump-merge-batch`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9b9cd0941726962f14bc6e787b6ccf035b28d18f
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9b9cd0941726962f14bc6e787b6ccf035b28d18f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-758-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9b9cd0941726962f14bc6e787b6ccf035b28d18f
**Review：** PASS

摘要：改動達成 commit 宣稱的目的。scan 把本輪全部 PR APPROVED 合成一則推 platform，與 pump.sh `push()` 每 pane 每輪只送一則的限制相符。排序沿用 `review_prio.priority`，再依編號。key 由排序後的 n-head 清單產生，清單或 head 改變就換 key。合併仍逐張經 pr-merge.sh 的閘門，沒有繞過 hooks 或 merge-guard。`merged_head` 查不到 commit 時回 False，等同原行為；已合入 task PR 的收尾仍由 worker 的 `land_merged_tasks` 處理，不受略過影響。automation.md、lifecycle.md、scripts.md 與兩個測試檔已同步。checks.md 列的疑似憑證（test_pr_per_task.py:116）不在本 PR 的 diff 內。本審查只讀程式碼，未執行測試。

不擋合併的後續建議：合併訊息改在 rows 迴圈結束後才加入 `out`，因此排在本輪所有 `platform-taskfail-*` 通知之後。這類通知只需記錄，但送往同一個 platform pane（冷卻 3600 秒），每則會讓整批合併晚一輪；原本編號較小的 APPROVED PR 會排在前面。patrol.log 2026-12-24 09:37 已有 `platform-taskfail-740` 占用該輪的實例（舊版程式）。退回中的 PR 通常只有少數幾張，延遲有限，合成一則後整體仍優於現況。建議後續把合併訊息放到 `out` 最前面。
