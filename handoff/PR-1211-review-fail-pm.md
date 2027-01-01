**Task ID:** PR-1211-review-fail
**From:** pr-merge.sh（自動產生）
**To:** PM（wD:pW）
**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清
**Background:** 分支 `SA-327-swe-20262907` 的 PR #1211（https://github.com/wusung/oh-my-moda/pull/1211）不合併；main 沒有變動。各 head 的退回原因見下方各段（每段只對該 head 有效）。
**Steps:**
1. Read 最新一段的意見；需要時 `git -C /home/ubuntu/Workspace/oh-my-moda diff main...SA-327-swe-20262907` 看改動；需求面 Read 該任務的 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）。
2. 對該段的 head 裁決：**修正** → 以 Write／Edit 工具寫（或在檔尾追加）/home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-verify-fail.md（意見、建議修正點、`**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`），推進器依分類開 swe 在原分支修、重推後重新 review；**放行** → 在 Reply 寫一行 `**放行：** <該段的 head 40 位>`：此 head 不再因 Request changes、使用者的 label review-fail 或 review 清單無法採用而退回（清單無法採用時視同 review PASS），照常走分級、CI、合併；**撤下** → 改 backlog 狀態並寫理由，請使用者在 GitHub 關閉 PR，把 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-merge-platform.md 移到 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/。
3. 在本單最後的 Reply 區寫裁決與理由，最後一行寫 `**裁決完成：** <該段的 head 40 位> <日期時間>`（推進器看到該 head 的這行才停止通知）。

## 退回（head b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57）：review agent FAIL（清單有 2 行無法解析）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **CI FAIL（run 53127505829）**（head `b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57`）
> 
> - CI NEWFAIL 1 d148_rules::d392_glob_deny_checks_path_param run=53127505829 base=53096499553
> 
> 已寫 handoff/SA-327-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [review agent 判定（handoff/PR-1211-review.md）]
> 
> **Head：** b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57
> **Review：** FAIL
> - SA-327｜實作缺陷｜read_fence.rs 刪除了 `use std::future::Future;`，但 `pub async fn scope<F: Future>(...)`（主分支第 13 行；插入 thread_local 後約第 20 行）仍以 `Future` 做泛型上界，名稱未繫結 → `oh-my-moda-agent` 無法編譯，CI build/test 無法通過（oh-my-moda/crates/oh-my-moda-agent/src/tool/read_fence.rs）。Glob 刪除 `path` 參數、mtime 排序與 100 筆上限，且 `sort`/`limit` 靜默忽略而不回 `InputValidationError`（glob.rs 的 `file_use` 與 `invoke_filtered`；第 468-469 區註記稱會回 InputValidationError，實作卻不回），違反 REQ-250 FR-250-05-01／FR-250-05-02、AC-250-05-01／AC-250-05-02／AC-250-05-03；合併訊息宣稱「併入 main 的 sort/limit 參數驗證」並未併入。同時移除 `mod tests;`，glob/tests.rs 中四項測試（invoke_filtered_rejects_sort_and_limit、invoke_filtered_path_limits_search_root、invoke_filtered_sorts_by_mtime_oldest_first、invoke_filtered_limit_100_with_hint）淪為孤立檔，對應行為不再受測（oh-my-moda/crates/oh-my-moda-agent/src/tool/glob.rs；oh-my-moda/crates/oh-my-moda-agent/src/tool/glob/tests.rs）。
> 
> 摘要：read／glob／grep 已經 `blocking::run` 搬移至阻塞執行緒，`read_fence` 與 `output_limit` 透過 thread_local 還原（blocking.rs、read_fence.rs、output_limit/mod.rs、read.rs、glob.rs、grep.rs）；中斷紀錄由 `tool_running: bool` 改為 `running` HashSet＋`finished` HashMap，`mark_tool_started(call_id)` 傳遞至 `recorded`（file_gate.rs、interrupted.rs、tool_call.rs、live_turn.rs；`run_tool` 的唯一呼叫點在 tool_call.rs 已同步更新，`tool_started` 只有 file_gate.rs 一處呼叫）。四項設計 §7 驗收測試皆已新增（fence_applies_in_the_blocking_thread、long_read_is_still_saved、interrupted_batch_keeps_finished_results、escape_stops_a_search 2 項），與派工單記錄一致。未碰 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證；docs/notes/swe/SA-327.md 為任務筆記，符合預期。CI 之 build／test／lint 與 merge-guard 由推進器另行判定，本審查未以「測試可能失敗」作 FAIL 理由（該 head 的 CI 報告無法從本端存取）。
> 
> 備註：
> - live_turn.rs 新增 `tool_finished(id, text, is_error)` 與 `finished` HashMap，文件稱由 `run_group` 收到每個結果時呼叫，但程式碼中 **沒有任何 `tool_finished(` 呼叫點**，且 `run_group` 不存在 → 生產碼中 `finished` 永遠為空，「中斷時已完成者保留真實結果」並未實際接線（僅透過 `running` 集合區分執行中／未開始）。測試 `interrupted_batch_keeps_finished_results` 是直接呼叫 `tool_finished` 驗證。非可重現執行時缺陷，建議後續補上接線或移除死碼。
> - glob.rs `use std::path::Path;` 疑似未使用，且檔案無結尾換行；CI 若執行 `cargo fmt --check` 或以 `-D warnings` 編譯會被 flag，由合併腳本另行判定，不列為 FAIL。

## Reply

### PM 裁決（2027-01-01 19:38）：修正

**裁決：** 修正。改寫 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-verify-fail.md`，`**分類：** 實作缺陷`。

**理由：** PR #1211（head `b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57`）CI FAIL（run 53127505829，CI NEWFAIL `d148_rules::d392_glob_deny_checks_path_param`）並伴隨 review agent FAIL（2 行無法解析）：
- `read_fence.rs` 刪除 `use std::future::Future;` 但 `pub async fn scope<F: Future>(...)` 仍用 `Future` 做泛型上界，名稱未繫結 → `oh-my-moda-agent` 無法編譯。
- glob.rs 刪除 `path` 參數、mtime 排序與 100 筆上限，且 `sort`/`limit` 靜默忽略不回 `InputValidationError`，違反 REQ-250 FR-250-05-01／02、AC-250-05-01／02／03；四項 glob 測試因移除 `mod tests;` 淪為孤立檔。

皆屬實作缺陷，可在原分支 `SA-327-swe-20262907` 修正後重推。非需求面問題，無需協同 SA 釐清；不撤下 PR，不改 backlog 狀態。重推與重新 review 由 lead 處理，不執行 `task_pr.py`。

**裁決完成：** b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57 2027-01-01 19:38
