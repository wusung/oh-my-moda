**Task ID:** PR-868-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-177 的 PR #868（swe 分支 `D-177-swe-20262494`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bb3bfd22fa436bba4cf1568536b904e7ebf3bd1d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-868/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-177 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-177-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-868/PR.diff | 59／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-868/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-868/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `bb3bfd22fa436bba4cf1568536b904e7ebf3bd1d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-868-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** bb3bfd22fa436bba4cf1568536b904e7ebf3bd1d
**Review：** PASS

**摘要：** D-177 只改 3 個檔（docs/notes/swe/D-177.md 筆記、doctor.rs 實作、doctor/tests.rs 測試），皆與任務相關；無 crates/ 外的 .rs、無備份／暫存檔、無巢狀重複目錄、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無憑證（與 checks.md 自動檢查一致）。doctor 遇 managed 非布林鍵（startup_error 存在）不顯示純粹 `OK`，輸出含鍵名與 managed 設定路徑，並以 `- warning:` 列出 report.warnings，rc 維持 0，符合 REQ-167 AC-167-07；未碰 AC-167-07a／AC-167-14e 的 managed 啟動失敗邏輯，不退步。新增測試 `doctor_emits_report_warnings` 自行建立臨時設定檔並以 `OMMD_SETTINGS_FILE` 指向，不再依賴 `~/*` 家目錄檔，修正 CI fail 根因（測試原依賴家目錄現有 hooks 載入警告，CI 無這些檔則 report.warnings 為空，斷言失敗）。

**備註：**
- managed 非布林時，`organization_policy` 輸出與 `report.warnings` 彙集的相同 startup_error（`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-config/src/settings/hook_policy.rs:154` `warnings.extend(startup_error.clone())`）會在 doctor 輸出兩次近似訊息（Organization policy 行與 `- warning:` 行），屬重複；AC-167-07 僅要求輸出含鍵名與 managed 路徑、不顯示純粹 OK、不中止，故不列為 FAIL。
- 測試以 `unsafe { std::env::set_var("OMMD_SETTINGS_FILE", ...) }` 全域設環境變數且不恢復；同 crate 測試共享程序，其他測試不讀該變數，屬可接受取捨。
- `disableAllHooks: "yes"`（非 managed 層）配合 PreToolUse `command: "x"` 是否確實產出 `report.warnings` 視設定解析層而定；測試斷言寬鬆，CI 未產出警告則測試失敗，屬推測性風險，由 CI 腳本另行判定，不列為審查 FAIL。
