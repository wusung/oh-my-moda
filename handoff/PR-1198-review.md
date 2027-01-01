**Task ID:** PR-1198-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-392 的 PR #1198（swe 分支 `D-392-swe-20262830`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 568b801ddef91412ddf47fe4176fd7a9d612a983
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1198/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-392 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-392-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1198/PR.diff | 333／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1198/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1198/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `568b801ddef91412ddf47fe4176fd7a9d612a983`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1198-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 568b801ddef91412ddf47fe4176fd7a9d612a983
**Review：** PASS

判定：PR #1198（D-392-swe-20262830）准許合入 main。

與 REQ-250 §5.5 / AC-250-05 對應（glob.rs、block.rs、scratchpad.rs）：
- AC-250-05-01：`file_use` 於 `path` 存在且非空時回 `FileUse::Path { key: "path" }`，否則 `FileUse::Glob { key: "pattern" }`；deny `Read(路徑)` 與 `blockReadsOutsideWorkingDirectories` 皆以 `path` 判定，`path` 指向被 deny 目錄時拒絕整次呼叫（glob.rs `file_use`；block.rs `access_of` 的 "glob" 分支；scratchpad.rs `exempts_search` 的參數鍵邏輯）。
- FR-250-05-02 / AC-250-05-03：`sort`/`limit` 被拒並回含參數名的錯誤（glob.rs `invoke_filtered` 參數檢查）；結果依修改時間舊在前、最多 100 筆、超過時附 `notes` 提示（glob.rs 輸出組裝）。新增 unit 測試 glob/tests.rs 覆蓋。
- FR-250-05-01 / AC-250-05-01：`path` 作為搜尋根目錄，預設 cwd（glob.rs `invoke_filtered` root 解析）。
- input_schema：僅 `pattern` required、新增 `path`、`additionalProperties: false`（glob.rs `input_schema`）。
- 結果經 `hidden.hides` 與 `read_fence` 逐檔過濾（glob.rs glob 迴圈）。

測試：新增 glob/tests.rs（file_use、input_schema、sort/limit 錯誤、path 限定根目錄、mtime 排序、100 筆上限與提示）與 d148_rules.rs 的 d392_glob_deny_checks_path_param / d392_glob_block_reads_checks_path_param（end-to-end）。swe 回報本機 cargo test 通過（glob 9、file_access 7、config block 37）、module_lint.py OK、GitHub quick_test QUICK PASS（run 53062190927、53063445024）。本回合唯讀審查，未自行重跑；CI 已顯示 PASS 者不以「測試可能失敗」作為 FAIL 理由（依 review 規則第 4 步）。

未見與任務無關的改動、無 scripts／hooks 更動、無備份暫存檔、無巢狀重複目錄、無 crates/ 外不會編譯的 .rs、無憑證、無合併衝突標記，亦未刪除既有行為。

**備註：**
- FR-250-05-05 文字要求 `*.txt` 在任何深度比對且不列目錄；本實作保留 main 既有的非遞迴行為（`*.txt` 僅比當前目錄，遞迴需寫 `**/*.txt`，且 glob 命中的目錄會被列出），commit 已明確寫「restore glob non-recursive behavior to match main」，D-392 說明也將遞迴／目錄過濾歸於 D-394。屬設計取捨／既存差異，不列為 FAIL，建議 D-394 追齊。
- `sort`/`limit` 由 `invoke_filtered` 內部回錯誤；若呼叫端先依 schema（`additionalProperties: false`）擋掉未宣告參數，該分支可能不達，屬防禦性程式碼，非缺陷。
- docs/notes/swe/D-392.md「測試結果」仍寫「待 GitHub 到 QUICK PASS」，與合併單已記錄的兩組 QUICK PASS 不一致，屬文件小錯，不影響判定。
