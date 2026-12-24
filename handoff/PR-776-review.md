**Task ID:** PR-776-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #776（分支 `pr/park-no-redispatch`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b27cd21315d8fc754c799b5a72f8702cc8c790b0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/PR.diff | 239／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-776/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b27cd21315d8fc754c799b5a72f8702cc8c790b0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-776-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b27cd21315d8fc754c799b5a72f8702cc8c790b0
**Review：** PASS

前一輪退回項已修正：`parked()` 在前置 PR 為 OPEN 或狀態查不到時都算停放，只有明確 MERGED／CLOSED 才往下重派；查不到時 `pr_state` 不寫快取，下一輪重查。swe-fix-start.sh 在取名額與寫派工單之前就 SKIP，不會再寫出無標記的新派工單。SKIP 行開頭與 verifyfail_route.py 的比對字串一致，兩種停放訊息都是首次記 log、之後 quiet、不推 triage。新增 `test_gh_failure_still_parked` 涵蓋不建 tab、不寫新單、不寫快取、重查 gh 與 route 結果。automation.md、roles.md、scripts.md 已同步。未見刪除既有行為、繞過防護、憑證外洩或無關改動。本次只讀，未執行測試；測試結果僅見於 coordinator 的回報。

不影響判定的提醒：（1）標記的 PR 編號寫錯或 gh 長期失效時，狀態會一直查不到，規則 10 只記一次 log，2b 也不通知，任務會無聲停住；建議後續加上持續查不到逾時通知 lead。（2）park_wait.py 檔頭 `parked` 用法的第二行是舊說明殘留，與第一行重複，且未提狀態查不到的情況。（3）roles.md 只寫 #N 仍 OPEN 時不開，未提狀態查不到也不開（automation.md、scripts.md 已寫）。（4）「合入後由 2b 通知 lead」須待缺陷 2（#778）合入才成立；前置 PR CLOSED 時規則 10 自動重派與 2b 不一致，coordinator 已記入 PROC-tla-swe-lifecycle 待定案。
