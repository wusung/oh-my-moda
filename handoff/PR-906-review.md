**Task ID:** PR-906-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-191 的 PR #906（swe 分支 `D-191-swe-20262533`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0155db42566da9c5f96203c18f32ca1bf095a6b5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-906/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-191 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-191-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-906/PR.diff | 477／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-906/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-906/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0155db42566da9c5f96203c18f32ca1bf095a6b5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-906-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0155db42566da9c5f96203c18f32ca1bf095a6b5
**Review：** PASS

判定摘要：D-191（PR #906）將專案層與 local 層的 autoMode 在設定合併時整個剔除，僅採用使用者層、managed、--settings/OMMD_SETTINGS_FILE，符合 REQ-067 的 FR-067-07／FR-067-08 與 AC-067-06～10。crates/oh-my-moda-config/src/settings/layer_merge.rs:388 在 `merge_candidates` 的 D-117 guard 之後呼叫 `project_auto_mode::strip`，於合併時排除，故對 `auto-mode config`、`auto-mode critique` 與分類器請求一律生效，非由各讀取處自行判斷（FR-067-07）。project_auto_mode.rs 僅於 `guard.is_project_file` 為 true（專案層／local，且非與使用者層／--settings 同一個檔）時移除整個 `autoMode`，其他鍵不動；每檔於 `settings` 類別 debug log 寫一行（絕對路徑＋可用來源，不含規則內容），debug 未啟用時不進入去重集；`absolute` 失敗回落原路徑，鎖中毒以 `into_inner` 取回（FR-067-08）。同一檔視為使用者層：HOME＝工作目錄時 `./.claude/settings.json` 採用；`--settings ./ommd.json` 同樣採用（AC-067-08）。新增測試覆蓋：project_auto_mode.rs 2 支（專案層移除、使用者層不碰）、layer_merge/tests.rs 3 支（user 值勝出、custom(--settings) 照常採用、warnings 不含 autoMode：且 permissions.deny 與 disable_auto_mode 於專案檔並存仍生效）、d191_project_auto_mode.rs 整合測試 4 支（config 與 defaults 相同且 critique 顯示「無需評估」、使用者層/managed/--settings/OMMD_SETTINGS_FILE 採用、同一檔視為使用者層、debug log 剛好 3 行含路徑且無規則內容／無 stdout/stderr 提示／無 autoMode 時 0 行）。AC-067-06／07／09／10 皆對應。docs/usage.md 增加 `settings` 除錯類別與 autoMode 忽略說明，並標註 D-191。自動檢查項目皆無異常：無 crates/ 外非關聯 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、未改 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑、無憑證。合併單所述本地驗證（cargo check --workspace --tests、d191 單元測試全過、d191 d044 auto_mode 20 通過、module_lint 基準未調高；d089_thinking 與 doctor 失敗與 D-191 無關）未在此 tab 獨立重執，僅以靜態簽名對照確認（受本單只讀範圍限制）。

**備註：**
- `static LOGGED` 去重於進程內持續；單一 CLI 呼叫中每檔仍僅寫一行，符合「每個檔一行」，同一測試二進位體內不同測試函數因各用獨立 tempdir 路徑不致誤判。
- `std::path::absolute` 穩定於 Rust 1.79，project 採 stable 工具鏈，編譯層面無顧慮。
