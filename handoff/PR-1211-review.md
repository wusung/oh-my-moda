**Task ID:** PR-1211-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-327 的 PR #1211（swe 分支 `SA-327-swe-20262907`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-327 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/PR.diff | 560／184 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1211/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1211-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57
**Review：** FAIL
- SA-327｜實作缺陷｜read_fence.rs 刪除了 `use std::future::Future;`，但 `pub async fn scope<F: Future>(...)`（主分支第 13 行；插入 thread_local 後約第 20 行）仍以 `Future` 做泛型上界，名稱未繫結 → `oh-my-moda-agent` 無法編譯，CI build/test 無法通過（oh-my-moda/crates/oh-my-moda-agent/src/tool/read_fence.rs）。Glob 刪除 `path` 參數、mtime 排序與 100 筆上限，且 `sort`/`limit` 靜默忽略而不回 `InputValidationError`（glob.rs 的 `file_use` 與 `invoke_filtered`；第 468-469 區註記稱會回 InputValidationError，實作卻不回），違反 REQ-250 FR-250-05-01／FR-250-05-02、AC-250-05-01／AC-250-05-02／AC-250-05-03；合併訊息宣稱「併入 main 的 sort/limit 參數驗證」並未併入。同時移除 `mod tests;`，glob/tests.rs 中四項測試（invoke_filtered_rejects_sort_and_limit、invoke_filtered_path_limits_search_root、invoke_filtered_sorts_by_mtime_oldest_first、invoke_filtered_limit_100_with_hint）淪為孤立檔，對應行為不再受測（oh-my-moda/crates/oh-my-moda-agent/src/tool/glob.rs；oh-my-moda/crates/oh-my-moda-agent/src/tool/glob/tests.rs）。

摘要：read／glob／grep 已經 `blocking::run` 搬移至阻塞執行緒，`read_fence` 與 `output_limit` 透過 thread_local 還原（blocking.rs、read_fence.rs、output_limit/mod.rs、read.rs、glob.rs、grep.rs）；中斷紀錄由 `tool_running: bool` 改為 `running` HashSet＋`finished` HashMap，`mark_tool_started(call_id)` 傳遞至 `recorded`（file_gate.rs、interrupted.rs、tool_call.rs、live_turn.rs；`run_tool` 的唯一呼叫點在 tool_call.rs 已同步更新，`tool_started` 只有 file_gate.rs 一處呼叫）。四項設計 §7 驗收測試皆已新增（fence_applies_in_the_blocking_thread、long_read_is_still_saved、interrupted_batch_keeps_finished_results、escape_stops_a_search 2 項），與派工單記錄一致。未碰 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證；docs/notes/swe/SA-327.md 為任務筆記，符合預期。CI 之 build／test／lint 與 merge-guard 由推進器另行判定，本審查未以「測試可能失敗」作 FAIL 理由（該 head 的 CI 報告無法從本端存取）。

備註：
- live_turn.rs 新增 `tool_finished(id, text, is_error)` 與 `finished` HashMap，文件稱由 `run_group` 收到每個結果時呼叫，但程式碼中 **沒有任何 `tool_finished(` 呼叫點**，且 `run_group` 不存在 → 生產碼中 `finished` 永遠為空，「中斷時已完成者保留真實結果」並未實際接線（僅透過 `running` 集合區分執行中／未開始）。測試 `interrupted_batch_keeps_finished_results` 是直接呼叫 `tool_finished` 驗證。非可重現執行時缺陷，建議後續補上接線或移除死碼。
- glob.rs `use std::path::Path;` 疑似未使用，且檔案無結尾換行；CI 若執行 `cargo fmt --check` 或以 `-D warnings` 編譯會被 flag，由合併腳本另行判定，不列為 FAIL。
