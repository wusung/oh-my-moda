**Task ID:** PR-602-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #602（分支 `pr/swe-facts-teardown`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 886a7473bf96c9c74c8c24344695a04450b0e79f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-602/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-602/PR.diff | 144／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-602/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-602/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-602/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `886a7473bf96c9c74c8c24344695a04450b0e79f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-602-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 886a7473bf96c9c74c8c24344695a04450b0e79f
**Review：** FAIL
- scripts/py/swe_facts.py｜實作缺陷｜「待拆除」沒有寬限期，會關掉 lead 剛開、派工單還沒寫好的 tab。lifecycle.md §1.2 的開工順序是 worktree add → tab create → pane run moda → 交接單，automation.md 規則 2 也記載「lead 先建 tab 再寫派工單」（1～2 分鐘，因此 unknown 有 SWE_UNKNOWN_GRACE 900 秒）。這段期間 h is None、n==0、工作樹乾淨；任務若曾有合入的 PR（lead 手動重派、同 Task ID 第二張 PR），task_merged 即成立並回 done，pump.sh 規則 2 對 idle 的 done 立即 herdr tab close。改動前同一狀態是 dev，只推一則訊息。註解「有派工單（剛開工…）不走這條」不涵蓋這段空窗。建議：待拆除須持續一段寬限時間（例如以 worktree 建立時間或 pump 計時檔起算，比照 SWE_UNKNOWN_GRACE）才判 done，不可用 HEAD 的 commit 時間起算（那是 main 的 commit 時間）；補「剛建 worktree、無派工單、有舊的已合入 PR → 不關 tab」測試，並同步 reference。
- scripts/tests/test_swe_facts_teardown.py｜實作缺陷｜test_fresh_unmerged_record_is_dev 與 test_no_ticket_untracked_file_still_dev 結果取決於時鐘，會偶發失敗。兩者寫 PR 紀錄後沒有固定 mtime；無派工單時 ht＝HEAD commit 的整數秒，handed() 以 int(mtime) > ht 判斷，base commit 與寫紀錄之間若跨過整秒，即走「n == 0 and handed()」回 wait，不是預期的 dev。ci.yml 的 Python unittest 步驟會跑本檔，偶發失敗會影響其他 PR。建議：兩個測試都以 os.utime 把紀錄 mtime 固定在 commit 時間之前（同檔 redo 測試已這樣做）。

摘要：已讀完整 diff（4 檔，144／3 行），並對照主 tree 的 swe_facts.py、pump.sh 規則 2、swe-redo-start.sh、swe-fix-start.sh。D-067 情境本身（別的 swe 分支已合入、無派工單、0 commit、乾淨）判定正確；兩支自動派工腳本都先寫派工單再開 tab，不受第一項影響，受影響的是 lead 手動派工。reference 兩檔已同步，未見憑證、繞過防護、無關改動或備份檔。以上為靜態審查，未執行測試。
非阻擋建議：新條件的 git status 與既有的 rev-list 都沒有檢查結束碼，git 失敗或逾時會被當成「乾淨」「0 commit」；此處結果是關 tab，宜在 git 失敗時不判 done。
