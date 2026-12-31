**Task ID:** PR-1104-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-241 的 PR #1104（swe 分支 `D-241-swe-20262784`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8d31d90652da0a469c6bac055b1091e6c5850e89
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1104/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-241 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-241-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1104/PR.diff | 220／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1104/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1104/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8d31d90652da0a469c6bac055b1091e6c5850e89`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1104-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8d31d90652da0a469c6bac055b1091e6c5850e89
**Review：** PASS

D-241 只改 managed 層的 skills/context/checkpoint 為逐鍵合併，其餘區段不動。sections::overlay 僅覆寫 managed 原始設定中「有設定」（非 null、非空物件）的單一鍵：skills.auto_load；context.autocompact、context.autoCompactWindow、context.summary_length、context.preserve_remember；checkpoint.enabled、checkpoint.max_checkpoints、checkpoint.cleanup_period_days。skills.paths 取各層聯集並去重（base 順序在前，managed 不重複者續接），managed 空陣列不清除下層。未寫出與 null 鍵保留下層；明寫預設值以 managed 為準（與 LayerKeys/is_set 與 overlay_managed 的現有規則一致）。providers 不動程式，僅補 a_provider_is_never_mixed_across_layers 證明同一供應商的 apiKey/baseURL 整筆取自同一層，不跨層混合。diff 全部讀完，與 Settings 欄位型別（skills.rs/context.rs/checkpoint.rs）及 disallowed::union_into 語意一致；未見 panic/unwrap-on-input、錯誤被吞掉、刪除既有行為、與任務無關改動、備份／暫存檔、巢狀重複目錄、scripts／hooks／.claude／.github／AGENTS.md 碰觸，或實際憑證（checks.md flags 的 docs/usage.md:4734 是 mTLS 用戶端金鑰說明，非實際金鑰，且本 PR 未動該行）。

docs 同步：docs/usage.md managed 一節與 oh-my-moda/docs/usage.md 已補 v0.12.0 逐鍵合併說明；新增 docs/notes/swe/D-241.md 筆記。測試：sections/tests.rs 新增 10 項 #[test]（保留下層其他鍵、明寫預設值蓋過、null 保留、paths 聯集去重與空陣列不清除）；provider_tests.rs 新增 1 項跨層測試。

**備註：**
- 合併單與 4ed6b55ee 訊息寫 sections/tests.rs 為「14 測試」，實際新增 10 個 #[test]（另 provider_tests 新增 1 個）；文字小出入，不影響程式，建議 lead 下一輪修訂。
- 本 PR 未包含 docs/test-reports/D-241.md / docs/qa/D-241.md；QUICK PASS（run 52967190521 等）僅見於合併單文字，建議平台合併前補回測試報告存檔（歸檔規則參照 [[sa-archive-cited-output]]）。
- 合併單「暫緩合併：lead 審查後補註解、測試與筆記」：本 PR 已同步加入 sections.rs 註解、10 項區段測試與 D-241 筆記，暫緩條件從 diff 看似已滿足，是否解除由 lead 決定。

**沿用判定：** 舊 head 8d31d90652da0a469c6bac055b1091e6c5850e89 的 PASS 沿用於新 head 49d7b77c1c8e4e1cab514f361c43aaca7b5a7462（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。
