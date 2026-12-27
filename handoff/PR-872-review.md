**Task ID:** PR-872-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-255 的 PR #872（swe 分支 `SA-255-swe-20262496`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 759d5319522ab2f8cd834d77e442cc8120aa0fb6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-872/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-255 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-255-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-872/PR.diff | 8／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-872/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-872/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `759d5319522ab2f8cd834d77e442cc8120aa0fb6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-872-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 759d5319522ab2f8cd834d77e442cc8120aa0fb6
**Review：** PASS

SA-255：PR #872 只動兩檔，8 行新增／3 行刪除。`oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs` 將 `eprintln!("{}", warnings.join(" ; "));` 改為 `for w in &warnings { eprintln!("{w}"); }`，多條啟動警告各占一行輸出、不合併，無警告時不印空行；所有警告仍印於 Session、版本號、`Type /help for available commands.` 之前，符合 REQ-249 FR-249-01 與 AC-249-01 三則警告情境（(c) 旗標棄用＋無效區段＋auto 生效）；同步更新內部註解。`docs/notes/swe/SA-255.md` 僅追加 `## 2026-12-27 swe-20262496 Redo` 節，記錄結果、根因、教訓，屬任務相關文件，不影響編譯。無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證。`cargo check --workspace --tests --offline` 通過；`cargo test --workspace --no-fail-fast --offline` 除 3 個未修改 crate 的既有失敗外全綠，與本改動無關。無 FAIL 項目。

**備註：**
- REQ-249 為草案狀態；AC-249-03／AC-249-04／AC-249-05 已由 PM 劃歸 SA-210/v0.11.0 或標記無法黑箱斷言，不在本 Redo 範圍，不列為阻礙。
- 交接單註明合併不進 platform 批次，由 pr-merge.sh 或使用者在 GitHub 以 merge commit 合併，與本 review 判定無關。
