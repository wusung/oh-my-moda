**Task ID:** PR-1226-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-410 的 PR #1226（swe 分支 `D-410-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 151be3e593a9d5dd4872d74eae4a0afa099dd1ce
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1226/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-410 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-410-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1226/PR.diff | 445／104 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1226/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1226/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `151be3e593a9d5dd4872d74eae4a0afa099dd1ce`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1226-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 151be3e593a9d5dd4872d74eae4a0afa099dd1ce
**Review：** PASS

全單已逐段讀完：PR.diff（16 檔，+445/−104）、checks.md、files.txt、D-410-merge-platform.md、REQ-296 規格，並對照工作樹中的相關模組（json_object、file_update/in_place、local_rules、print_local/print_output_style/print_stream、accept_program、import、mcp/config、main.rs 宣告）。

判定要點：
- AC 全面達成：目標檔為壞 JSON、讀取失敗或頂層非物件時，`/output-style`、`ommd import`（含 `--dry-run`）、`ommd accept-program`、`ommd mcp logout` 皆回錯誤、非零結束碼、不寫入，原內容保留（d410_no_overwrite.rs 的 7 個測試皆對應驗證）。檔案不存在或只有空白時照常建立。
- 參數錯誤結束碼不變：`/output-style nosuch` 仍結束碼 0，符合 REQ-296 AC-296-08。
- 呼叫端皆已改全：`print_local`/`print_stream`/`print_output_style` 新增 `failed` 欄位並傳遞至結束碼；各建構點已補齊，無遺漏。
- 共用讀寫遷入 `json_object`（`read_object_or_empty`/`write_file`/`reject_links`），`local_rules` 委派並保留原行為（空白檔仍拒寫）；錯誤訊息僅含路徑與行列，不洩漏檔案內容（憑證檔也走此路徑）。
- 原地寫入沿用 D-375 `in_place`（inode/權限/連結不變；新建檔 0600）；`accept-program` 清單改原地寫入；`import` 寫入連結目標並保留連結，`/output-style` 對符號連結拒寫。
- `docs/usage.md` 已同步說明 v0.12.0 行為變更；`docs/notes/swe/D-410.md` 補上衝突根因與教訓。
- checks.md 自動檢查皆無異常：無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源類／策略面路徑。`docs/usage.md:4887` 的 private-key 啟發式命中為既存內容，本 diff 未觸及，不列為本單問題。
- CI：本環境無法重跑 quick_test；以合併單記載的 `oh-my-moda-cli d410_` QUICK PASS（7 passed；run 53269070382）為準，靜態檢視未發現會導致編譯或該批測試失敗的問題。

**備註：**
- `mcp set_token`（登入／匯入）在憑證檔已損毀時會一併回錯，先前會靜默重置為空；這是 D-410「不覆寫壞檔」的嚴格讀取設計取捨，非本單缺陷。
- 本環境未獨立驗證 CI；若 CI 結果與合併單記載不符，以 CI 結果為準再判。
