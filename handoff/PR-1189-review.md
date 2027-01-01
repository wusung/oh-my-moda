**Task ID:** PR-1189-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-375 的 PR #1189（swe 分支 `D-375-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** eaeeec827fc6e6a95dc281d2b82944b49a18f9e7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-375 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/PR.diff | 930／105 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `eaeeec827fc6e6a95dc281d2b82944b49a18f9e7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1189-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** eaeeec827fc6e6a95dc281d2b82944b49a18f9e7
**Review：** FAIL
- D-375｜實作缺陷｜oh-my-moda/crates/oh-my-moda-config/src/file_update/in_place.rs 的 `replace_content`（PR.diff:1158-1165，缺陷行 1162）：寫入失敗後回滾寫入長度取 `new.len().max(old.len())`，並 truncate 到 `new.len()`；新內容比舊內容長且寫入中途失敗時，檔案恢復成「舊內容＋補齊到新內容長度的換行」，不等於原始舊內容，違反同檔第 994 行「寫入失敗時寫回舊內容並回報錯誤」。重現：`replace_content(file, b"{"old":1}", b"{"new":"longer"}")`，寫入在第 2 位元組失敗後，檔案為 16 位元組 `{"old":1}\n\n\n\n\n\n`，預期 10 位元組 `{"old":1}`；新增單元測試 `in_place/tests.rs:1217` `a_failed_write_restores_the_old_content` 第一個案例（old 較短）會因此斷言失敗。此為上一輪 review（D-375-verify-fail.md #1-2）要求修正、本 head eaeeec827f 尚未修正的缺陷；repo 中無該 head 的 CI 結果（上一輪 run 53047619935 為舊 head 235cd804df），非以 CI 推測而判。
**備註：**
- docs/usage.md 的 `private-key` 提示為既存內容（checks.md 舊行號 4883，現已位移）；本單 diff 僅動 1948–1952 兩行，未引入新憑證。docs/notes/swe/D-375/prefix.out 中的 FAKE-NEW-KEY 為假金鑰探針資料，非真憑證。
- notebook_edit::save 改為檔案不存在即回錯誤，但其唯一呼叫端 invoke 已先以 fs::read 讀取該檔（notebook_edit.rs:67），故不刪除既存行為。
- main.rs sa384 模組改為註解係與 main 合併時的解決方式（主線已刪除 plugin_mcp），與驗收單說明相符。
- `d375_` 沙箱整合測試須 bwrap，本審查無法執行，未以其判定；四項「寫入失敗應保留原檔」測試的目錄唯讀／暫存檔被目錄佔據情境，已由 `in_place::overwrite` 目錄寫入檢查與 save_registry 暫存檔佔據檢查覆蓋。
