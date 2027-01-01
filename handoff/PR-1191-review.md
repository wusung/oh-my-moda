**Task ID:** PR-1191-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-414 的 PR #1191（swe 分支 `D-414-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bd5af978e504f0c7804b48cff17687173cabf9d2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-414 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/PR.diff | 799／64 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `bd5af978e504f0c7804b48cff17687173cabf9d2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1191-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** bd5af978e504f0c7804b48cff17687173cabf9d2
**Review：** PASS

**備註：**
- 全文已讀完 28 個改動檔（799+／64-），皆圍繞 D-414 managed 設定損毀中止啟動，無與任務無關的改動、無 scripts／hooks／備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無新增憑證（docs/usage.md:4878 private-key 為既有內容，非本 PR 新增）。
- main.rs:117 `--version` 已在 `exit_if_broken` 之前結束，`--help` 由 clap 處理，均不觸碰 managed 閘門；`update`/`install`/`doctor` 經 `can_recover` 跳過，AC-2 符合。
- managed_policy::load 對整檔非物件、0 位元組、非 UTF-8、目錄、斷掉連結、權限不足、deniedModels 數字/布林/物件皆 abort + exit 1，錯誤僅含路徑與鍵名/行列，不回顯內容（managed_policy/tests.rs 已驗證不洩漏 SENTINEL）。
- 單一欄位型別錯誤取最嚴格值並警告（LOCK→true、DISABLE→"disable"、IGNORE→移除鍵、DefaultOnly→[]、Denied 字串→單項清單），KEYS 與 docs/usage.md 表一一對應，AC-4／AC-6 符合。
- availableModels 空清單/null/僅保留字於 managed 層回傳 Some([])，model_allowed 僅允許 admin_default_models（model.name、env.OMMD_Model 經別名展開），使用者層仍視為未設，AC-7 符合。
- doctor_warnings() 於損毀時列出「managed 設定 <路徑>：<原因>（ommd 不會啟動）」並不中止 doctor，AC-4 符合。
- 新 d414_managed_abort.rs E2E 測試涵蓋不可解析檔、不可讀路徑、hook 鍵型別錯誤、deniedModels 型別、空 availableModels、doctor/version/--bg/mcp add；d179/ac12~ac16、sa384 T8、sa359 已改為 assert_aborted（結束碼 1、無請求、stderr 含「未啟動：managed 設定」），d177 改為警告+結束碼 0，sa395 移除連線後寫 managed.json 的「managed deny」案例，皆與「啟動讀一次快照、啟動後改檔不重讀」契約一致。
- CI：d179_broken_settings_mcp、sa384_plugin_mcp_policy GitHub QUICK PASS；d177/sa395 前輪 QUICK PASS；merge-guard 無新失敗（2377dcc630 已還原 handoff/）。不以「測試會失敗」作 FAIL 理由。
- 推測性風險（非缺陷，列於此不列 FAIL）：managed_settings_path() 回傳 Some(path) 但檔案不存在時 load 回傳 Ok(None) 不中止；managed 檔本質可選，單元測試已明確預期 load(不存在) → Ok(None)，未見測試涵蓋「設定 env 但檔案缺失」的情況，若需 fail-closed 建議由 lead 另評估。
