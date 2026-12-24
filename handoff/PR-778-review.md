**Task ID:** PR-778-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #778（分支 `pr/park-scan-fix`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** e3e6d54020adedd907fd4fbc54da421592bdb7f0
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e3e6d54020adedd907fd4fbc54da421592bdb7f0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-778-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** e3e6d54020adedd907fd4fbc54da421592bdb7f0
**Review：** PASS

摘要：已讀完整份 diff，並對照主 tree 的 park_wait.py、swe_facts.py、pump.sh 規則 2／2b、測試共用的 Repo 類別與 PROC-tla-swe-lifecycle-coordinator.md。本 review 只有讀取工具，沒有執行測試；以下是讀碼結論。

缺陷 2：pr_opened 改為紀錄指向本任務且 Head 含分支目前 commit 才算已開 PR。修正輪的舊紀錄、作廢歸檔的紀錄不再擋通知。merge-base 失敗（例如 Head 不存在於本機）時視為未涵蓋，結果是照常通知，不會靜默漏掉。取不到分支 commit 時只看「已合入」行，與收尾清掉 worktree 的情況相符。PR #757 要求的「開 PR 後再寫 Reply 不重新通知」仍成立，因為判斷沒有用 mtime。

缺陷 3：CLOSED 分支的 tab 檢查與 MERGED 相同；停放快照仍在檢查 tab 之前更新，原有的裁決判斷不受影響。

新增 4 項測試涵蓋上述情況，既有測試的前提讀碼核對後仍成立。automation.md、roles.md、scripts.md 與檔頭說明已同步。沒有發現無關改動、繞過防護或憑證外洩。

備註（不影響判定）：前置 PR 已關閉而原 swe 的 tab 仍開著時，lead 不會收到 2b 通知，規則 2 會照 handoff 階段催原 swe 開 task PR。這是缺陷 3 指定的行為，且與 MERGED 一致；若希望這種情況先由 lead 裁決，可與該單 16:57:30 所列的「CLOSED 是否自動重派」一併定案。
