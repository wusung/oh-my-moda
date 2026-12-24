**Task ID:** PR-778-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #778（分支 `pr/park-scan-fix`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** dd3eb872cf5a8cba88c3fe2b02b4c0ad3de894ee
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/PR.diff | 99／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-778/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `dd3eb872cf5a8cba88c3fe2b02b4c0ad3de894ee`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-778-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dd3eb872cf5a8cba88c3fe2b02b4c0ad3de894ee
**Review：** PASS

摘要：改動達成 commit 宣稱的兩項目的。缺陷 2：`pr_opened` 除了指向本任務的 worktree／分支，還要求紀錄的 Head 含分支目前 commit；歸檔紀錄須有已合入行才算；worktree 與分支都清掉時只看已合入行。已合入行由 pr_merge.py 的 `task_post_merge` 追加，使用者在 GitHub 合併後的收尾也走同一處，不會因此漏判。缺陷 3：CLOSED 通知比照 MERGED，原 tab 已關才發，與 PROC-tla-swe-lifecycle 單第 3 項及 TLA+ README 的 `NoDoubleHold` 說明一致。新增 4 個測試涵蓋舊輪紀錄、Head 為後代、作廢歸檔、清掉 worktree／分支、tab 仍開或 tab list 無法解析。automation.md、roles.md、scripts.md 與檔頭說明已同步；沒有無關改動、繞過防護或憑證。本審查只讀，沒有執行測試。

不擋合併的邊界情況，建議後續處理：前置 PR 已關閉而原 tab 仍開著時，`evaluate` 回 NO，規則 2 照常催原 swe 開 PR（pump.sh:84、98），本 PR 之後 lead 在這段期間也收不到裁決通知；swe 若照催促開出 PR，`pr_opened` 成立，裁決通知就不會再發，與「前置 PR 關閉由 lead 裁決、不自動開工」的原意有落差。規則 2 的催促是既有行為（PR #757 review 已列為不擋合併），可改為此情況不催開 PR，並讓 tab 可關或另行通知 lead。
