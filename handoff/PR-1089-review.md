**Task ID:** PR-1089-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-168 的 PR #1089（swe 分支 `D-168-swe-20262764`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 65be4fab296479f8c4512ee87122233ec9158ad3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1089/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-168 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-168-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1089/PR.diff | 403／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1089/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1089/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `65be4fab296479f8c4512ee87122233ec9158ad3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1089-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 65be4fab296479f8c4512ee87122233ec9158ad3
**Review：** PASS

摘要：D-168（PR #1089）8 個檔案改動皆在宣告範圍內：docs/notes/swe/D-168.md（新筆記）、docs/usage.md（行為表），以及 oh-my-moda/crates/oh-my-moda-config/src/settings/ 下的 merge.rs（resolve_enforce 第一引數改為 managed_enforce(managed.as_ref())，merge_and_validate 行數不變）、policy_layers.rs（PolicyRaw 增 has_keys；新增 managed_enforce；resolve_enforce 改以 managed.is_some() 判定 managed 層存在，並分兩種忽略警告）、policy_layers/tests.rs（新 6 項 d168_*）、settings/tests.rs（load_policy_isolated 可見度改為 pub(super)；req175_enforce_all_denied_blocks_startup fixture 調整為以 managed 層供 enforce，斷言未變），it/main.rs 依字母序註冊 d168 模組。無 scripts／hooks／.claude／.github／AGENTS.md 改動，無 crates/ 外 .rs，無備份／暫存檔、無巢狀重複目錄、無合併衝突標記、無憑證。

與 REQ-175 FR-175-02／AC-175-16 對齊：managed 層存在（設定檔載入且至少一個鍵）時 enforceAvailableModels 僅讀 managed，未設該鍵視為 false 並對 file 層輸出恰一條「managed settings 存在但未設 enforceAvailableModels，視為 false；已忽略 {src} 的設定」；managed 為 {} 或不存在時讀 file 層且不出該警告；型別錯誤仍視為 false 並出「已由 managed settings 設定」警告，不誤判為「未設」（新增 d168_managed_invalid_enforce_is_not_reported_as_unset 驗證）。OQ-9 保持：managed 僅設 enforce、清單在 file 層時仍以 file 清單改道，忽略警告 0 條（d168_managed_enforce_only_file_list_oq9）。端到端 3 項以 OMMD_MODEL=moda 與單一條 stub 驗證送出模型與警告條數（managed {"cleanupPeriodDays":30} → moda＋1 條；{} / 無 managed → haiku＋0 條）。CI：oh-my-moda-config --lib 1278 通過、oh-my-moda-cli d168_ 3 項通過、module_lint MODULE-LINT OK 1612。

備註：
- commit 36e33a142 訊息仍含「回退 file 層」字句（lead 審查第 6 點要求後續不再出現，該 commit 已提交且不 amend；文件與後續 commit 訊息均未再使用，屬既存瑕疵，不影響行為，列於備註而非 FAIL）。
- docs/notes/swe/D-168.md 第 13 行把「恰一條忽略警告」寫成未設 enforce 的一般行為，實際前提是 file 層也有設 enforceAvailableModels；表述略寬，屬文件小錯，不影響判定。
- PR.diff 成品最後一個 hunk 尾端略有截斷，僅遺失不變的內文，所有 +／- 改動行皆完整可見，不隱藏任何改動內容。
