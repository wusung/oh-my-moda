**Task ID:** PR-1244-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-415 的 PR #1244（swe 分支 `D-415-swe-20263104`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 738f510127dd2fe21e23b6ad1fa3558b2fbabaa6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1244/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-415 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-415-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1244/PR.diff | 273／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1244/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1244/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `738f510127dd2fe21e23b6ad1fa3558b2fbabaa6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1244-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 738f510127dd2fe21e23b6ad1fa3558b2fbabaa6
**Review：** PASS

本單一任務 D-415（PR #1244）：`availableModels` 允許清單送出前把關，並修正 D-168 managed 層存在但未設 `enforceAvailableModels`（視為 false）與 file 層並設 `availableModels`/`enforceAvailableModels` 的衝突（REQ-175 AC-175-16）。

逐項核對：
1. 需求：已讀 `oh-my-moda/docs/requirements/sa/REQ-175-model-allowlist.md`；本單落點在 `model_gate.rs` 送出前把關補允許清單（與 D-411 同一處），deny 優先於 allow（FR-175-06），未設 `availableModels` 時零行為變更（FR-175-14）。
2. `model_access.rs` `gate()`：以 `Settings::model_allowed()`（`provider/policy.rs:16`，確認存在）串 `with_allowed()`；比對邏輯模型名，自訂供應商走 `is_allowed_custom`；涵蓋 `OMMD_MODEL`、別名環境變數、`--model`、`settings model.name`、`--continue`、代理檔取不到模型清單時、auto-mode critique、自訂供應商。
3. `merge.rs` D-168 修正：managed 有鍵但無 `available_models` 且合併後 enforce=false → file 的 `availableModels` 視為未設（僅受 `deniedModels`）。逐案追蹤 AC-175-16：managed `{"cleanupPeriodDays":30}` → `available=None`，送出預設 `moda`（1 個請求）＋恰一條「已忽略」警告；managed `{}` 或不存在 → 讀 file，送出 `haiku`，無忽略警告。與 `d168_managed_enforce.rs` 三則測試斷言（請求筆數=1、模型名、`ignored_warnings()==1`）一致；該測試為 run 53273402240（base 4e28521ed0）NEWFAIL，本 PR 第三 commit `738f510127` 已修正。
4. 測試：`cli/tests/it/d415_model_allowlist.rs` 新增（`d415_` 前綴、依字母序於 main.rs 註冊，d414 與 d416 之間），8 條測試，每條「清單外 0 請求」vs「只差一個條件的清單內有請求」對照；隔離 HOME、127.0.0.1 stub、假金鑰；未寫真實 `/etc`。d415 測試皆由 managed 層自設 `availableModels`，不受 `merge.rs` D-168 分支影響；既有 `req175_*` 設定層測試與 d168 三測試斷言未變，無回歸。
5. 檔案衛生（checks.md 已核）：無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動；`docs/usage.md` 僅增一行說明；`docs/notes/swe/D-415.md` 為新增撰寫筆記。checks.md 列出的 `docs/usage.md:4919` private-key 為既存文件內容，本 diff 未觸碰，不列為問題。
6. CI 注意：本地未產出 head 738f510127 的測試報告（`docs/test-reports/D-415*` 不存在）；D-415 回報的 runner 結果（d415_ 8 passed、d411 13 passed、config --lib 1374 passed、module_lint OK）係前一個 commit 4e28521ed0；第 3 點之正確性已以條文＋程式邏輯逐案驗證，非推測，不列為 FAIL 理由。

**備註：**
- 須由 GitHub Runner 對 head 738f510127 跑 `quick_test test oh-my-moda-cli d415_` 與 `d168_`，以及 `test oh-my-moda-config --lib`、`module_lint.py`；此為合併前流程必要規範，非本單缺陷，不影響本判定。
- 不合併、不移除 worktree、不直接執行 gh；合併由 platform 以 pr-merge.sh（merge commit）處理，非資源／策略面路徑，不改由使用者 GitHub 合併。
