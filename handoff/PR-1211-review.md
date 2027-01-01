**Task ID:** PR-1211-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-327 的 PR #1211（swe 分支 `SA-327-swe-20262907`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 024262f2d52b26c0d011c061003d1fa379240083
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-327 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/PR.diff | 619／140 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `024262f2d52b26c0d011c061003d1fa379240083`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1211-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 024262f2d52b26c0d011c061003d1fa379240083
**Review：** PASS

SA-327（PR #1211，head 024262f2d52b26c0d011c061003d1fa379240083）逐讀完畢，22 檔 619+/140-。對應需求：REQ-300 FR-300-02 (a)(c)、REQ-172 FR-172-22、REQ-250 FR-250-05-02/03/05。驗收條件皆由合併單宣稱通過：glob 單元測試 6/6、d392 整合測試、d148_rules 13/13、blocking 2/2；cargo check 無錯誤（本地 quick_test check QUICK PASS local 024262f2d；GitHub CI QUICK PASS run 53139342507）；fence_applies_in_the_blocking_thread、long_read_is_still_saved、interrupted_batch_keeps_finished_results、escape_stops_a_search 皆通過。

逐項核對結果：
- 無 crates/ 外 .rs、無巢狀重複目錄、無備份/暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無憑證；改動僅圍繞 SA-327（glob path 參數 deny/blockReads 補檢查、sort/limit 回 InputValidationError 並恢復 mtime 排序與 100 筆上限、同步讀檔工具移阻塞執行緒、中斷紀錄逐一呼叫、相關測試）。
- 簽名變更呼叫點皆同步：`invoke_filtered` 改 `&Arc<HiddenPaths>`（mod.rs trait 與 glob/grep/file_access 實作及測試呼叫）、`mark_tool_started(call_id)`（file_gate → interrupted → live_turn `tool_started(id)`）、`run_tool(&tool_call.id, …)`（tool_call.rs）。
- glob：`sort`/`limit` 非 Glob 參數回 `InputValidationError`（FR-250-05-02）；結果依 mtime 排序、最多 100 筆、超過附 `(Showing 100 of …)` 提示，且以 `impl GlobTool` 的 `ranked_files` 實作；不含 `/` 的樣式改 `**/{pattern}` 於任意深度比對（FR-250-05-05）；每筆結果同時過 `hidden.hides` 與 `read_fence::allows`（FR-172-22、path 參數 deny 與 blockReads 皆檢查）。
- grep：同樣移入 `blocking::run`；walkdir 保留 `hidden.hides` 過濾，symlink 條目額外檢查 `read_fence::allows`（FR-172-22 (b)(c)）。
- read：同步讀檔移入阻塞執行緒，並補對路徑本身的 `read_fence::allows`；`page.rs` 改用 `blocking_current().or_else(|| current())`，使阻塞執行緒內仍能取輸出上限並存檔（long_read_is_still_saved）。
- 中斷紀錄：`tool_running: bool` 換為 `running: HashSet<String>` + `finished: HashMap<String, (String, bool)>`；`recorded` 對 ToolResult 逐一移除；中斷時已完成者保留真實結果、第一個執行中者標 RUNNING、其餘 SKIPPED（live_turn/tests.rs 新增 `interrupted_batch_keeps_finished_results`）。
- 新增檔：tool/blocking.rs（spawn_blocking + Cancelled 旗標、fence/limit 執行緒還原）、tool/blocking/tests.rs（2 測）、tool/read/tests.rs（4 測，含 long_read_is_still_saved、over_256kb_read_is_rejected）、crates/oh-my-moda-cli/tests/it/escape_stops_a_search.rs（PTY Esc 中斷 grep，D-217 §7／AC-300-09）並註冊於 it/main.rs；read_fence.rs 補 `use std::future::Future;`、`current()`、`enter_blocking`（edition 2024 需顯式匯入）；config block/fence.rs 新增 `for_testing`。

**備註：**
- `tool_finished()` 僅新增定義與單元測試呼叫，本 PR 未見生產端（run_group 等）呼叫點，`finished` 對照於後續並行路徑併入前不會被寫入；執行時中斷行為等效於現行（第一個執行中 RUNNING、其餘 SKIPPED），非退化，屬後續 PR 備註料。
- glob 未對「只列檔案、不列目錄」做額外過濾（pattern `*` 會將同名目錄列入），此為與 main 相同的既有行為，本 PR 未變更，亦非本次驗收條件範圍。
- grep 的 `path` 引數本身未再次經 read_fence 檢查（僅遞迴進入的 symlink 條目檢查），與 main 現況相同，非本 PR 退化。
- 本審查僅執行唯讀檢查，未自行運行 cargo/CI；PASS 以合併單所載本地與 GitHub CI 結果為準。
