**Task ID:** PR-1130-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1130（分支 `pr/restart-bg-check`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** e6ee4b947e7bf22e976c4f5667a8ec8a9d58e04b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1130/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1130/PR.diff | 31／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1130/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1130/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1130/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e6ee4b947e7bf22e976c4f5667a8ec8a9d58e04b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1130-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e6ee4b947e7bf22e976c4f5667a8ec8a9d58e04b
**Review：** PASS

靜態審查（未執行測試，未查 CI 結果）。`restart-tabs.sh` 在送 `/exit` 前呼叫 `swe_close.py idle-check`，非 0 即跳過；`bypass-guard.sh` 在 `touch` 冷卻檔前做同一檢查，有背景工作不重啟、不起算冷卻。`local B` 與賦值分行，結束碼沒有被遮蔽；`python3 -I` 下同目錄模組由 `swe_close.py` 的 `sys.path.append` 載入；畫面讀不到時視為不可重啟。改動與 commit 宣稱一致，`automation.md` 已同步，未見無關改動或繞過防護。

**備註：**
- `scripts/restart-tabs.sh` 的背景工作檢查沒有延後上限（規則 2 關 tab 有 `BUSY_MAX` 3600 秒）：卡住的背景行程會讓該 tab 一直無法重啟，需人工處理；`bypass-guard.sh` 期間每次閒置事件與巡檢都會記一行 log。
- `scripts/restart-tabs.sh:3` 的用法註解寫「每行 OK/FAIL」，現在多了 `SKIP`。
- `scripts/bypass-guard.sh` 檔頭「exit 0＝已處理（重啟或冷卻中）」未列入「有背景工作暫不重啟」。
- 若背景工作在 `bypass-guard.sh` 檢查通過後、`restart-tabs.sh` 複查前才出現，結果為 `SKIP` 但冷卻檔已更新，該 tab 會等 30 分鐘才再試。
- `screen_busy` 也掃捲動紀錄：最新的 `✻` 列之後若有內文提到「N shells still running」之類字樣，可能誤判為忙碌而不重啟（方向偏保守）。
