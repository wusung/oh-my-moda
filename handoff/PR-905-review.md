**Task ID:** PR-905-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #905（分支 `pr/swe-cap-auto`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 890ab15c34fd8aea01c52c60fe1bdcda2cb73f45
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-905/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-905/PR.diff | 174／10 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-905/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-905/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-905/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `890ab15c34fd8aea01c52c60fe1bdcda2cb73f45`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-905-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 890ab15c34fd8aea01c52c60fe1bdcda2cb73f45
**Review：** PASS

本 PR 只改動流程/推進器與 reference 檔（6 檔，174 加／10 刪），無 crates/ 程式碼、無資源類／策略面路徑（pr_policy.py 未動），無合併衝突標記、無備份／暫存檔、無憑證外洩。commit 訊息「推進器：swe 上限依 NIM 限流自動調整（限流降到下限、恢復滿 30 分鐘升到上限）」與實作一致：swe_cap.py 新增 auto/tick，NIM 速率 ≤ 基準一半時降到使用者設定下限，速率回到基準並持續 30 分鐘（UP_AFTER=1800s）後升到上限；set/reset 會關閉自動模式，agent 工作階段不可 set/auto（資源上限屬使用者決策）；pump.sh 規則 17 每輪以 lead pane 執行 tick，輸出經 push 節流（同一 key 30 天只送一次），不會轟炸 lead。roles.md、automation.md 規則 17、scripts.md 已同步更新說明；test_swe_cap.py 補充自動模式降、升、等待時間、通知、手動關閉與 agent 不得開啟的測試。未發現可重現的缺陷、未達成的驗收條件、安全或資料遺失問題，或會讓流程腳本讀錯的文件內容，故判 PASS。

**備註：**
- `auto` 參數用 `([1-9])-([1-9])` 全比對並以字串比較下限≤上限；因為只允許單位數字 1～9，字串比較結果與數值相同，不誤判。
- `tick` 在上限不變且先前變更尚在 NOTICE_KEEP（6 小時）內時會重複印出同一通知行，但 pump.sh 的 push 以 `swe-cap-<at>` 為 key 並設 30 天冷卻，同一調整不會重複推送。
- 自動模式開啟後，`show` 不再顯示「（預設）」，因為上限已由自動調整寫入 `swe-cap`，屬預期行非「預設」。
