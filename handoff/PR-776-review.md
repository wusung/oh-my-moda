**Task ID:** PR-776-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #776（分支 `pr/park-no-redispatch`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 845ee79070a6786af4da92812bedc76f47b9b3ba
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/PR.diff | 221／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `845ee79070a6786af4da92812bedc76f47b9b3ba`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-776-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 845ee79070a6786af4da92812bedc76f47b9b3ba
**Review：** FAIL

- scripts/py/park_wait.py｜實作缺陷｜`parked()` 把「前置 PR 狀態查不到」當成「沒有停放」：`pr_state` 在快取滿 `PARK_PR_TTL`（300 秒）後重查，`gh pr view` 失敗或逾時回 ""，`parked()` 回 None、exit 1，swe-fix-start.sh 便往下開新 swe。前置 PR 仍 OPEN 時，只要一次 gh 暫時失敗，且有名額、記憶體足夠，就會重現本 PR 要修的缺陷 1。後果不會自行恢復：swe-fix-start.sh 寫出的新派工單編號較大且沒有標記，之後 `latest_task_ticket` 取到新單，停放永久失效。gh 暫時失敗有實例：docs/coordination/patrol.log 第 49364、52323、52361、52367 行（2026-12-11「gh pr list 失敗（暫時性）」）。建議：有標記但狀態查不到時，本輪不開 swe（印可辨識的 SKIP 行，verifyfail_route.py 不推 triage，下一輪重查），只有明確 MERGED／CLOSED 才照常重派；補「有標記＋gh 失敗 → 不建 tab、不寫新派工單」測試，並同步 reference。

其餘核對結果：前置 PR 查得到狀態時，停放判定、快取、最新派工單選取（含 rel-swe、Task ID 前綴相近）、verifyfail_route.py 的首次記錄與之後 quiet，讀碼均符合 commit 目的；未見刪除既有行為、繞過防護、憑證外洩或無關改動。本次只讀，未執行測試。

不列入退回的提醒：reference/automation.md 規則 10 與 swe-fix-start.sh 註解寫「#N 合入／關閉後由 2b 通知 lead」，但規則 10 的任務都有 PR 紀錄，紀錄指向同一 worktree／分支時 `scan` 會因 `pr_opened` 略過，目前不會通知；這是已另案追蹤的缺陷 2，修好前該敘述不成立。另外 #N 關閉未合入時，規則 10 會自動開 swe，與 2b「推 lead 裁決、不自動開工」不一致；此行為在本 PR 之前就有，建議在處理缺陷 2、3 時一併定案。

