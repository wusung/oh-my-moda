**Task ID:** PR-778-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #778（分支 `pr/park-scan-fix`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 2cea3dd470fc32cd094ea84085acbea98322e8e8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/PR.diff | 138／29 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2cea3dd470fc32cd094ea84085acbea98322e8e8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-778-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2cea3dd470fc32cd094ea84085acbea98322e8e8
**Review：** FAIL
- .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜park_wait.py 那列寫「原 swe 的 tab 仍開著 → MERGED、CLOSED 都不發」，但 scan 的 CLOSED 分支只要 tab list 可解析就發（tab 仍開著時 tab_note 註明），test_scan_closed_notifies_even_when_tab_open 也驗這個行為；文件與實作相反，lead 依文件會誤判不會收到裁決通知。
- .claude/skills/oh-my-moda-workflow/reference/roles.md｜實作缺陷｜生命週期段仍寫「#N 被關閉未合入且原 swe 的 tab 已關 → 推 lead 裁決」，與 scan 實作（tab 開著亦通知）不符，流程改動未同步。
- scripts/py/park_wait.py｜實作缺陷｜模組 docstring 的 scan 用法段（diff 第 62–67 行）寫「兩者都要原 swe label 的 tab 已關」，CLOSED 實作已改為不以 tab 關閉為前提（只有 tab list 無法解析才不發）；docstring 與程式不符。

摘要：程式邏輯面（evaluate 的 CLOSED 分支、pr_opened 的 Head 覆蓋判斷與 archive 規則、branch_tip／covers、hooks-test 的 CLOSED 放行與未追蹤檔擋下）讀過，與對應測試一致，未發現邏輯錯誤。checks.md 標的 hooks-test.sh:789–790 的 credential 字串是既有 deny 測試的路徑清單，不在本 PR diff 範圍，不列為問題。FAIL 原因僅限上列三處文件與實作不符，修正文件後重推即可再審。
