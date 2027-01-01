**Task ID:** PR-1127-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-366 的 PR #1127（swe 分支 `D-366-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d52f1783ffdc557b3fd0842a4dbf88caf5c99662
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1127/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-366 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-366-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1127/PR.diff | 302／29 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1127/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1127/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d52f1783ffdc557b3fd0842a4dbf88caf5c99662`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1127-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d52f1783ffdc557b3fd0842a4dbf88caf5c99662
**Review：** PASS

摘要：D-366（PR #1127，head d52f1783ffdc557b3fd0842a4dbf88caf5c99662）三個 commit 的改動僅涉及 pluginRedirects 導向行為、使用說明範例、單元測試與 d263/d366 整合測試；未改 scripts／hooks、無備份暫存檔、無巢狀重複目錄、無衝突標記、無 crates/ 外的 .rs、無實際憑證。三項驗收條件均符合：(1) 目標無安裝紀錄或安裝目錄不存在時，紀錄不變並以 stderr 印一行警告（state.rs apply_plugin_redirects；mod.rs 將警告 eprintln）；(2) 舊版已停用的外掛不自動啟用，警告附 `ommd plugin enable <名稱>`（state.rs not_applied_warning、state/tests.rs apply_plugin_redirects_tells_how_to_restore_a_disabled_source）；(3) 使用說明範例已改為可安裝目標 `corp-plugin`（usage.md hunk @@ -4808,13 +4808,15 @@）。四個既有單元測試已補上已安裝目標，d263 對照組同樣補上，並新增 d366_plugin_redirects.rs 三項整合測試。CI 在 head 已顯示 lib 318／d366_ 3／d263_ 29 項全通過，不以測試結果為 FAIL 理由。PR 文件與 commit 訊息均未引用 REQ 編號，故無需對照 REQ。
checks.md 旗出的 docs/usage.md:4869（private-key）為 mTLS 客戶端金鑰說明文件，非本 PR 所改且非實際憑證，不列為缺陷。

備註：
- 「啟用後不會再被停用」的前提是目標仍未安裝；目標可載入後，導向會照常套用（來源再被停用、目標接過），與 D-366 前既存語義相同，非退化。
- enable.rs 不會清除 `redirected_to`；目標安裝後再執行 `ommd plugin list` 會再次導向，屬既存導向語義而非 D-366 退化。
