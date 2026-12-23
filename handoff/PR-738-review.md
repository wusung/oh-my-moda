**Task ID:** PR-738-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #738（分支 `pr/ommd-screen-approval-menu`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 8a9052110293edbe15bb5b773e9d7d359e5dc626
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-738/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-738/PR.diff | 620／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-738/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-738/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-738/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8a9052110293edbe15bb5b773e9d7d359e5dc626`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-738-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8a9052110293edbe15bb5b773e9d7d359e5dc626
**Review：** PASS

摘要：已讀完整 diff，並對照 SA-355 交接單的五點裁決與 REQ-316 FR-316-08～10、20、21、26、27、AC-316-25。新選單只在按鍵提示緊貼上分隔線時判 blocked；逐字重現選單後有空白進度列、進度列有字、工具結果、排隊區夾在中間等反例都不判 blocked。舊 `[y/n]` 判斷保留在新選單判斷之前；`classify()` 拆分後，fixedbar 在沒有底部區的折行詢問仍回 exit 1，ommd-agent-report.sh 的訂閱路徑不變。lib-roles.sh 與 ommd-agent-report.sh 只改註解，automation.md、scripts.md 已同步，未見繞過防護、憑證或無關改動。

驗證範圍：本審查只讀，沒有執行測試；上述結論來自逐段閱讀程式與測試，測試結果以 CI 為準。

不擋合併的備註：若 B1 沿用 layout.rs `fit()` 把提示列截斷（而非由終端折行），窄於約 38 欄的草稿提示與窄於約 30 欄的 B3 提示會截在關鍵字之前，`HINT_RE` 認不出而判 working。規格未寫明提示列在窄畫面是截斷或折行；FR-316-26 要求提示看得到，現有測試的提示列以折行或未截斷的寬度為主。請在既定的「B1 合入後以實際擷取核對」時加測 20～37 欄。
