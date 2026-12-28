**Task ID:** PR-916-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #916（分支 `pr/swe-cap-queue`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b74e819910d76e68581eacf6f241d64bb08bb952
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-916/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-916/PR.diff | 42／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-916/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-916/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-916/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b74e819910d76e68581eacf6f241d64bb08bb952`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-916-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b74e819910d76e68581eacf6f241d64bb08bb952
**Review：** PASS

檢查摘要：PR #916（pr/swe-cap-queue，4 檔 42+/32-）僅改動 NIM swe 自動上限調整的判斷依據，commit 訊息「推進器：swe 自動加減改看 NIM 實際排隊，不再要求所有金鑰恢復滿速」與實際改動一致。規則 17 的 automation.md 與 scripts.md reference 已改為「10 分鐘內 5 個請求排隊超過 30 秒→降下限；連續 30 分鐘無排隊過久且合計速率 ≥20/min→升上限」，與 scripts/py/swe_cap.py 的 SLOW_WINDOW/SLOW_DOWN/UP_RATE/UP_AFTER 及 tick() 邏輯完全對應；pump.sh 規則 17 僅委託 scripts/py/swe_cap.py 檔頭，無舊邏輯殘留；pump.sh 規則 3 呼叫的 throttle-check 子命令與 CLI 契約未變更。test_swe_cap.py 已改寫為以 slow 陣列建立狀態檔，各測試案例（4 個慢請求不降、5 個降、未滿 30 分鐘不升、中途再排隊重新計時、合計速率不足不升）與新邏輯對應。自動檢查無衝突標記、無備份／暫存檔、無憑證外洩，未觸碰 crates/ 與 scripts/py/pr_policy.py 資源／策略面。

**備註：**
- nim-rate.json 之 slow 欄位由 repo 外的 ~/.config/litellm-moda/adaptive_rpm.py 寫入；nim_rate() 讀不到 slow 時回 None，自動模式將不調整（scripts/py/swe_cap.py:64-68）。既有文件僅記錄 rate/基準速率（tasks/coordinator.md §3），repo 內無 slow 寫入端，建議確認 adaptive_rpm.py 輸出是否含 slow，不足則補寫入端或降級相容。寫入端在 repo 外，無法在此判定是否為缺陷，故不列為 FAIL。
