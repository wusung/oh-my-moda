**Task ID:** PR-651-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #651（分支 `pr/pr-hold`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 3ae391a5057afacac028508bce852fd2fae7bad1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-651/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-651/PR.diff | 194／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-651/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-651/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-651/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3ae391a5057afacac028508bce852fd2fae7bad1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-651-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3ae391a5057afacac028508bce852fd2fae7bad1
**Review：** PASS

前次 FAIL 的缺陷（退回後才寫入或移除「暫緩合併」行，PR 紀錄 mtime 變新而不再派修）已修正：lib-roles.sh merge_facts 在 verify-fail 不比紀錄新時，改以 merge_record.py refail 比對「最後退回的 head＝紀錄 Head」補判 fail，並保留 label_fixed 例外；merged() 與 swe_facts.py 的 fix／conflict 判斷同步處理。對應測試已補在 test_merge_record.py、test_swe_facts_stage_order.py 與 smoke-test.sh。

其餘核對：暫緩判斷位於 merge-guard、衝突、review、CI 之後與分級之前，check／status／run 三種模式都回 WAIT；該 WAIT 行不符合 pr_pump.py 的 RE_WAIT 與 RE_CONFLICT，不會重開 review、誤推衝突或推 platform 合併；work_audit 判 QUEUED；task_pr.py 重推保留該行且不重複；reference 文件已同步；未發現繞過防護。checks.md 列的兩處疑似憑證（pr_lib.py:100、test_pr_per_task.py:116）不在本 PR 的新增行內。

不阻擋合入的觀察：修正 swe 已開工後才寫入暫緩行，且 swe 已 commit 新 head、尚未以 task_pr.py 重推就閒置時，swe_facts 會判 wait 而關 tab。此時 refail 仍使 merge_facts 判 fail，規則 10 會另開 swe 接手重推，能自行恢復，代價是多開一次 tab。

本次只讀程式碼與 diff，沒有執行測試；以上由程式碼路徑推得。
