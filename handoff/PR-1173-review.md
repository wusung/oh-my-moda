**Task ID:** PR-1173-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-426 的 PR #1173（swe 分支 `D-426-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d5cc13207127557d5e0e3a160ef80d4d36aca94b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1173/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-426 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-426-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1173/PR.diff | 117／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1173/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1173/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d5cc13207127557d5e0e3a160ef80d4d36aca94b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1173-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d5cc13207127557d5e0e3a160ef80d4d36aca94b
**Review：** PASS

D-426 的驗收條件（backlog.md 欄位：兩路徑佔位為目錄、狀態與行內 JSON 可寫、空目錄釋放後刪除）皆有對應測試覆蓋。`protected()`（policy.rs）將 `~/.local/state/ommd/worktrees` 與行內設定目錄從預設 `Mark::Json` 改為 `Mark::Dir`；`Mounts::read_only`（mounts.rs）依 `Mark` 建立目錄佔位並唯讀掛載；`Mounts.Drop` 由內而外釋放，空目錄移除、有內容則保留並移除標記。新增 `policy/tests.rs` 三個單元測試（目錄佔位/唯讀掛載/主機寫入、上層遺失後清除、舊版 JSON 檔案僅清除佔位、使用者同名檔不動）與 `it/d426_sandbox_state_dirs.rs` 一個 bwrap 整合測試（`main.rs` 已註冊），與 `quick_test.py test oh-my-moda-cli d426_`「1 passed」的驗收記錄一致。分支頭已為 `git merge main` 的合併提交（第二父為 main）；checks.md 確認無殘留衝突標記、無巢狀重複目錄、無備份／暫存檔、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無資源／策略路徑、無憑證；`docs/notes/swe/D-426.md` 為任務相關修正筆記。無 REQ 編號，以 backlog.md D-426 欄位為規格。

**備註：**
- CI 執行 53052733051 的 PASS 未以網路獨立複核，判定以交接單記錄與本地讀碼為準；編譯未在本機重跑（本 tab 權限僅允許審查程式碼與測試邏輯）。
- 與 SA-199-pr1 改同一段程式碼，backlog.md 註記本單排在它之前，合併順序請 platform 依此處理。
