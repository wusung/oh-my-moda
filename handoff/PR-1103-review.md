**Task ID:** PR-1103-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-240 的 PR #1103（swe 分支 `D-240-swe-20262783`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0bc7e1fc89905bc60366a96504689aad87044e7e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1103/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-240 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-240-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1103/PR.diff | 623／124 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1103/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1103/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0bc7e1fc89905bc60366a96504689aad87044e7e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1103-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0bc7e1fc89905bc60366a96504689aad87044e7e
**Review：** PASS

D-240 實作符合 REQ-081 FR-081-08～10 與 AC-081-06～12：`modelPricing` 物件含 `multiplier` 或 `overrides` 時以 Claude Code 格式解析，否則沿用既有格式；`multiplier` 限定 (0, 10] 並套用至所有算得出的費用；`overrides` 五項費率缺一不可、範圍 0～10000、`cacheWrite` 只填未寫的寫入欄位、寫了但無效時整列捨棄、單價照寫值不加計 1.1；內建模型 ID 鍵亦適用帶日期與雲端供應商的 ID，完全相同鍵優先、非內建鍵只比對完全相同名稱；`longPrompt` 僅 `claude-haiku-5-5` 可用且依單次請求提示 token 數分級；無效列與 `multiplier` 單獨捨棄，其餘照用；每個問題在 stderr 警告一次並寫出鍵路徑與原因，`-p` 與 `ommd usage` 皆印警告，stdout 不受影響，狀態列不顯示；只讀 managed 層，使用者／專案層與 `--settings` 不生效。既有格式（數字、物件、`*`、`…PerMillion` 別名）行為不變，缺費率仍以 0 計並警告。新增 `d240_model_pricing.rs` e2e 測試並擴充 model_pricing、price_table、run_cost 的單元測試，分別對應 AC-081-06／07／08／09／10／11／12；CI 在同一 head 已顯示 config 1312、agent 1656、cli d240_ 3／sa034_ 11／sa100_ 5／--lib 318 項通過。

備註：
- docs/usage.md:4759 的「private-key」疑似憑證係既存內容，不在本 PR 改動的 hunks（3180～3199）內，不列為本批問題。
