**Task ID:** PR-757-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #757（分支 `pr/park-waiting-swe`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** abe52ec551ed46f0f81000d273ae53926bb158c9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/PR.diff | 491／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-757/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `abe52ec551ed46f0f81000d273ae53926bb158c9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-757-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** abe52ec551ed46f0f81000d273ae53926bb158c9
**Review：** FAIL
- scripts/py/park_wait.py｜實作缺陷｜scan 以「PR 紀錄 mtime > 派工單 mtime」判斷已開 task PR，swe 開 PR 後再寫派工單 Reply 就失效，與 automation.md 寫的「開出 PR 即停」不符。情境：前置 PR 合入時 tab 仍開著（HOLD），或 lead 在同一張派工單追加接續段（D-194-swe-20262332.md「接續 2」即如此，步驟 6 開 PR、步驟 7 才寫 Reply），標記仍在 → 派工單比紀錄新 → 規則 2b 每 6 小時推 lead「請派 swe 接續」，PR 已開或已合入也不停，可能重複派工。swe_facts.py 檔頭已載明 swe 追加 Reply 不得使 wait 退回 handoff，此處應同樣改以紀錄內容判斷（分支／Head／已合入，含 handoff/archive/），不要只比 mtime；test_scan_stops_after_redispatch_or_pr 只測紀錄較新的順序，請補「開 PR 後再寫 Reply」的測試
- scripts/py/park_wait.py｜實作缺陷｜前置 PR CLOSED 時，訊息要 lead 裁決「接續、改等別的 PR 或作廢」並把結果寫在該派工單 Reply，但 scan 不讀 Reply 結論，也不查 backlog 狀態。lead 照做選「作廢」時沒有新派工單、也沒有 PR 紀錄，標記仍在 → 每 6 小時重推同一則裁決要求，沒有終止條件。請加上停止條件（例：同 work_audit.py，backlog 該列不是 In Progress 或派工單已結案即略過），或在訊息與 reference 明寫裁決後須刪除標記，並補測試

以上為讀碼推得，本角色沒有 Bash，未執行測試。已核對且未發現問題：hook 只在 handoff 階段且 park_wait.py 回 exit 0 時放行，查詢失敗照擋；圍欄區塊與引用內的標記不算；未追蹤檔、執行中程序會擋下；wt-cleanup.sh 不會移除未合入的停放 worktree（逾 24 小時只刪 target/）；reference 四檔已同步。checks.md 列的疑似憑證是既有的防護路徑說明與測試行號，本 PR 沒有新增憑證內容。
