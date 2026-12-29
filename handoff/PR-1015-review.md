**Task ID:** PR-1015-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-307 的 PR #1015（swe 分支 `SA-307-swe-20262666`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8d58a5df4f6019c1a1ee2380450323dc59e6d731
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1015/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-307 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-307-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1015/PR.diff | 222／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1015/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1015/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8d58a5df4f6019c1a1ee2380450323dc59e6d731`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1015-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8d58a5df4f6019c1a1ee2380450323dc59e6d731
**Review：** PASS

SA-307 第 2 批（PR #1015）：設定檔 `permissions.defaultMode` 無效時只將該鍵退回 `default`，同檔的 allow／deny／ask 與其他設定照常載入，且不因此 fail-closed；`ommd doctor` 新增 `Invalid settings` 段列出檔案、鍵名與 6 個允許值，無問題時不顯示，結束代碼仍為 0。已對照 REQ-289 FR-289-02 與 AC-289-03 逐條核對：

- `permission_mode/invalid_value.rs` 新增 `reset()`：值為字串且非合法模式時改寫為 `default` 並回傳失敗說明；非物件或 `permissions` 缺失時不動作；訊息不回寫無效值（NFR-153-06）。`from_file.rs` 與 `layer_merge.rs` 均在解析區段前呼叫，第二次呼叫於值已為 `default` 時為無害 no-op。
- `settings/report.rs` 新增 `invalid_and_other_warnings()`，以 `settings 區段無法解枍（` 做切分依據；`doctor.rs` 將其單獨列於 `Invalid settings` 段，不計入一般警告。型別錯誤的其他鍵（如 `deny` 非陣列）仍 fail-closed。
- 單元測試：`invalid_value/tests.rs`（僅替換該鍵、合法／缺失值不動、`mode` 與 `defaultMode` 雙鍵優先序）、`layer_merge/invalid_mode_tests.rs`（同檔規則仍生效、不落入較低層、managed 檔亦為 `default`、其他型別錯誤仍 fail-closed）；`managed_tests.rs`、`sa307_permission_mode_values.rs` 現有測試因行為變更做對應維護。
- 端到端：`tests/it/sa307_invalid_settings_mode.rs`（允許／拒絕規則仍生效、模式為 `default`、`doctor` 列出檔案與 6 個允許值、退出碼 0）；驗收腳本 `SA-255.sh` 的 W2 正規式已同步新格式。
- Scope 檢查（checks.md）：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、未動 scripts／hooks／.claude／.github／AGENTS.md、無憑證。

未發現可重現的缺陷、未達成的驗收條件、安全或資料遺失問題；判定 PASS。

備註：
- `layer_merge.rs:249` 將 `drop_invalid` 與 `reset` 寫在同一行，可拆開以利閱讀，屬樣式問題，不影響編譯與行為。
- `reset()` 於 `defaultMode` 缺失時會將舊鍵 `permissions.mode` 的無效值同樣退回 `default`，略超 FR-289-02 僅提 `defaultMode` 的範圍；此為 OQ-2 舊鍵過渡期的合理處理，不列為缺陷。
- `doctor` 現會把所有「settings 區段無法解析」的失敗（不限 defaultMode，例如 managed 非布林鍵）歸入 `Invalid settings` 段，較先前輸出為一般警告有呈現方式變更，屬本 PR 設計，非回歸。
