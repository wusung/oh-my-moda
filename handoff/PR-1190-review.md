**Task ID:** PR-1190-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-433 的 PR #1190（swe 分支 `D-433-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 77d70274436468cf9f152dfe243d8a3140409016
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1190/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-433 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-433-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1190/PR.diff | 649／74 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1190/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1190/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `77d70274436468cf9f152dfe243d8a3140409016`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1190-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 77d70274436468cf9f152dfe243d8a3140409016
**Review：** PASS

摘要：D-433（PR #1190）實作「沙箱命令不可建立原本不存在的憑證與授權檔」，涉及 SSH、Claude Code 與 ommd 三類憑證位置。程式碼變更集中於 oh-my-moda-agent 與 oh-my-moda-config 兩個 crate，並新增整合測試與單元測試。

核對項目：
- 驗收條件：與 main 無衝突、可合併（handoff/ 已還原；task_guard GUARD PASS）；oh-my-moda-cli d433_ 整合測試 7 項通過、0 失敗（CI QUICK PASS，run 53113286026）；scope 限於 SSH、Claude Code 與 ommd，符合「其他服務由 D-437 處理」。
- 無 REQ 編號引用，無須核對 requirements/sa。
- 無巢狀重複目錄、無備份／暫存檔、無衝突標記、未動到 scripts／hooks／.claude／.github／AGENTS.md、無資源類／策略類路徑、無憑證。
- 程式碼修正：credentials.rs 新增 Absent 列舉與 placeholders()；placeholder.rs 新增 Store／PrivateDir Mark，並將 PrivateDir 設為 0o700；policy.rs 新增 add_credential_placeholders 將可寫範圍內的憑證位置設為唯讀並標記（僅非使用者明列位置）；store.rs 遷移邏輯改用 has_store()；config credentials.rs 新增 PLACEHOLDER_STORE 與 has_store()，readable_store_path 視沙箱佔位為不存在。
- 測試：d433_absent_credentials.rs 7 個整合測試（不可建立、既有檔案保持隱藏、僅使用者 allow_write 開放、佔位存活超過建立命令、主機寫入存活、不可寫 home 不建立佔位、列明子路徑仍可寫）；placeholder/tests.rs 新增 PrivateDir 權限測試；credentials/tests.rs 新增佔位存檔與 legacy 回退測試。靜態核對未發現明顯正確性缺陷、未刪除既有行為、未吞錯誤。

**備註：**
- PR.diff 列出多個 handoff/ 他任務（D-350、D-353、D-375、D-384、D-411、D-416、D-423、D-426、D-429、D-432、D-443、D-445、D-446、SA-050、SA-170、SA-401、SA-448）及 PR-1138、PR-1147、MAIN-CI-fail 的交接單變更，這些非 D-433 本身變更。依 D-433 合併單，handoff/ 已以 `git checkout main -- <檔>` 還原，`git diff main -- handoff/` 應為空；此處僅以程式碼變更與 CI 結果判定，未因 handoff/ 列項獨立列 FAIL。若 `git diff main -- handoff/` 非空，則違反「 handoff/ 改動已還原」驗收條件，需任務分支重推後修正。
- docs/notes/swe/D-433.md 為 D-433 swe 筆記，記錄衝突退回與修正教訓，屬任務相關文件，非問題。
- main.rs 的 `// d422` 註解行被移除、`mod d433_absent_credentials;` 新增，屬與 main 合併後測試清單錨點的正常調整。
