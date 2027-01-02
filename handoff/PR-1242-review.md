**Task ID:** PR-1242-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-447-drive 的 PR #1242（swe 分支 `D-447-drive-swe-20263102`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** abec423986c05194965a2e1be71224960334f1d4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1242/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-447-drive | /home/ubuntu/Workspace/oh-my-moda/handoff/D-447-drive-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1242/PR.diff | 119／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1242/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1242/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `abec423986c05194965a2e1be71224960334f1d4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1242-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** abec423986c05194965a2e1be71224960334f1d4
**Review：** PASS

判定摘要：PR #1242（D-447-drive-swe-20263102）三項修法與 D-447-drive 驗收條件一致：
1. pr_pump.py scan：PR APPROVED 時以 `out.insert(0, merge_push(...))` 將合併指令插入推送清單最前，不等整輪；合併指令為 platform pane 第一則（每輪每 pane 一則）。
2. pr_merge.py：release_slot 在 conflict 與 暫緩合併 兩處均以 `if self.mode != "status"` 守護，--status 唯讀模式不呼叫 release_slot、不刪除 merge-check 狀態檔。（user-merge 路徑原本已有相同守護，未動。）
3. 新增 scripts/tests/test_d447_drive.py，4 個測試方法分別驗證上述三項；gh/herdr/CI 均用替身，不跑 cargo、不寫真實 GitHub。

無 crates/ 變更、無憑證、無衝突標記、無備份/暫存檔、無巢狀重複目錄；未改 pr_policy.py（非資源／策略路徑）。合併單與 diff 中無 REQ 編號，故不另對照需求文件。

備註：
- PR 說明/合併單寫「新增 6 個 D-447-drive 測試」，實際新增測試方法為 4 個（「不刪狀態檔」併入兩個 status 測試的斷言），係敘述口徑差異，不影響判定。
- 本審查僅判讀程式碼正確性；CI build/test/lint 與 merge-guard 結果由推進器腳本另行判定。
