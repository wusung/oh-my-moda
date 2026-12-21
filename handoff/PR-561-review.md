**Task ID:** PR-561-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-209-swe-ommd-edit-failure-defect 的 PR #561（swe 分支 `SA-209-swe-ommd-edit-failure-defect-swe-20262126`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fa0bddca11689c071ab574fc2ee403014e462511
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-561/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-209-swe-ommd-edit-failure-defect | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-561/PR.diff | 76／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-561/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-561/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `fa0bddca11689c071ab574fc2ee403014e462511`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-561-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fa0bddca11689c071ab574fc2ee403014e462511
**Review：** PASS

SA-209-swe-ommd-edit-failure-defect（PR #561）判定通過。diff 僅含 crates/oh-my-moda-agent/src/tool/edit.rs 與 crates/oh-my-moda-agent/src/tool/edit/tests.rs（76 行新增／11 行刪除），與合併單所列改動檔一致；無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs 檔、無憑證，自動檢查項目皆不誤。

程式碼層面：read_normalized 偵測並回傳 BOM（UTF-8 / UTF-16 LE / UTF-16 BE）、write_preserving 將偵測到的 BOM 寫回檔案開頭並保留 CRLF，old_string／new_string 與檔案內容先經相同 \r\n/\r → \n 正規化後再比對與替換；對應根因說明的 2-2.c（BOM 寫回遺失）與 2-4（CRLF old_string 比對失敗回歸）兩項缺陷。UTF-16 BOM 偵測後仍由 String::from_utf8 解碼，屬既有行為，本次未改變且非本任務範圍。未見邏輯錯誤、使用者輸入導致的 panic／unwrap、被吞掉的錯誤，亦未刪除既有行為。

測試層面：tests.rs 新增 edits_utf8_bom_crlf_preserves_bom_and_line_ending 與 edits_crlf_old_string_with_crlf_matches，並將 edits_utf8_with_bom 斷言改為保留 BOM；edit 模組共 9 測試，符合驗收條件 9/9。合併單未列 REQ 編號，requirements/sa 下亦無 SA-209 對應需求文件，無需額外對照 REQ 驗收。

建議合入 main；cargo check／cargo test 的最終通過由 CI 腳本另行判定。
