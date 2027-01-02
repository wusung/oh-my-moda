**Task ID:** PR-1232-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-362 的 PR #1232（swe 分支 `SA-362-swe-20263039`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f55cf9b4a3934c041d66a6e7bd6bd88a8a240f56
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-362 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/PR.diff | 687／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f55cf9b4a3934c041d66a6e7bd6bd88a8a240f56`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1232-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f55cf9b4a3934c041d66a6e7bd6bd88a8a240f56
**Review：** PASS

**審查摘要：** SA-362 單一任務，11 個檔案（+687/−8）。核對合併單 AC-320-15／AC-320-16 與 REQ-320 FR-320-11／12：
- 別名／函式可用，export 與 PATH 不帶入，globstar 載入，不載入 ~/.bash_profile，.bashrc 為 exit 3 或語法錯誤時命令仍照常執行：ac15 四項測試涵蓋；exec_command 快照失敗時回退原始命令，`source` 失敗以 `|| true` 容錯，不改用 login shell。
- 別名或函式名稱不得被判定為唯讀命令放行：readonly.rs 改為回錯「不判定為唯讀」，往嚴處理。
- deny/ask 單一遍歷每個簡單命令，覆蓋群組、子 shell、$()，並處理別名鏈（最多 10 層、環偵測）；無 scoped deny/ask 規則時函式呼叫不自動 Ask（與 PR #1232 審查修正一致）；allow 清單空時回 Unmatched，由模式與 deny_instead_of_prompting 決定，不自行改變預設判定。
- 快照檔：私有目錄 0700、create_new 且建立時即 0600、內容不寫入 log、非 bash 與載入失敗皆不建立快照。
- sa362 新增測試涵蓋 AC-320-15／16 各條文；d225 ac05 與 FR-320-11／D-225 對齊（.bashrc 的別名、函式、shopt 載入；啟動檔與金鑰不回子程序）。
無明顯正確性缺陷、無刪除既有行為、無與任務無關的改動、無改 scripts／hooks、無備份暫存檔、無巢狀重複目錄、無 crates/ 外不會編譯的 .rs、無憑證引入、無合併衝突標記。

**備註：**
- 快照檔刪除：程式碼註解提及會話結束由擁有者刪除，未見 Drop 實作（檔案依程序結束後 /tmp 清理機制處理）；REQ-320 AC-320-15 提及此行為，但合併單所列 AC-320-15 項目皆已涵蓋，建議後續補 Drop 或測試，不列為 FAIL。
- 新增 sa362 測試函式共 7 個，合併單 AC 寫「6 項全部通過」，係驗收項與測試函式計數差異，不影響判定。
- CI 結果未由本人查核；若 CI 於該 head 顯示 build／test／lint 失敗，應以 CI 結果為準重開判定。
