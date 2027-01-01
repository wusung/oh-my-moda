**Task ID:** SA-327
**PR:** #1211 https://github.com/wusung/oh-my-moda/pull/1211
**分支：** SA-327-swe-20262907
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
**Head：** ccad479e5896ea7829cd1b85ac51c8d1a3935318
**標題：** 讀取工具移到阻塞執行緒、中斷紀錄逐一呼叫
**開立：** task_pr.py 2027-01-01 14:57:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-327（PR 1）
**分支:** SA-327-swe-20262907
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-swe-20262907.md
**正本:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-pr1-lead.md

**git log --oneline main..HEAD**
04455cbf23 SA-327: 修正 long_read 測試為輸出上限存檔摘錄情境，補 escape_stops_a_search PTY 測試
ccad479e58 SA-327: 修正 escape_stops_a_search PTY 測試，使用 auto 權限與 stub 請求同步
0541140793 SA-327: 修正 long_read_is_still_saved 斷言（PR 1）
cfc1e25706 SA-327: 修正 fence 測試：圍外路徑確實在圍欄外（PR 1）
06f8da719e SA-327: 中斷紀錄改為逐一呼叫（PR 1 commit 2）
310c92675b SA-327: 讀取工具移到阻塞執行緒（PR 1 commit 1）

**改了哪些檔與原因**（crates/oh-my-moda-agent 與 crates/oh-my-moda-config；SA-327 相關）：
- tool/blocking.rs（新）：`blocking::run` 將 read／glob／grep 的同步讀檔移到阻塞執行緒；呼叫端先取出 `read_fence` 圍欄與 `output_limit` 上限，於阻塞執行緒內以 thread_local 還原；future 被丟棄時 `Cancelled` 為真，work 逐檔檢查後提早結束；panic 回傳工具錯誤且不帶出檔案內容。
- tool/blocking/tests.rs（新）：`fence_applies_in_the_blocking_thread`、`allows_without_fence_is_permissive`。
- tool/read.rs：`invoke` 搬進 `blocking::run`，新增 `read_fence::allows` 檢查（漏帶圍欄會列出圍外檔案）。
- tool/read/tests.rs（重寫）：`long_read_is_still_saved` 改為驗證「超過輸出上限但能讀取 → 結果為摘錄並附存檔路徑，存檔內容完整」，並加「拿掉 output_limit 帶入時不會產生摘錄」與「超過 256 KB 報錯」兩項測試。
- tool/read/page.rs：`number_lines` 優先讀阻塞執行緒的 `output_limit` 上限。
- tool/glob.rs：`invoke_filtered` 改 `&Arc<HiddenPaths>`，搬進 `blocking::run`，逐檔檢查 `Cancelled`。
- tool/grep.rs：同上，逐檔檢查 `Cancelled`。
- tool/mod.rs：註冊 `blocking` 模組；`Tool::invoke_filtered` 隱藏路徑參數改為 `&Arc<HiddenPaths>`。
- tool/read_fence.rs：新增 `current()` 與 `enter_blocking`（阻塞執行緒同步圍欄）。
- tool/file_access.rs：`invoke` 的 `hidden` 參數改為 `&Arc<HiddenPaths>`。
- tool/file_access/tests.rs：適配新簽名。
- loop_/file_gate.rs：`run_tool` 加 `call_id`，執行前 `tool_started(call_id)`。
- loop_/interrupted.rs：`mark_tool_started` 加呼叫 id 參數。
- loop_/tool_call.rs：`exec_single_tool` 呼叫 `run_tool` 時傳入 `tool_call.id`。
- history/live_turn.rs：`tool_running: bool` 換成 `running: HashSet<String>` + `finished: HashMap<String,(String,bool)>`；`tool_started(id)`/`tool_finished(id,text,is_error)`；`finish_interrupted` 對缺少結果的呼叫依序採用 `finished` 真正結果 → 執行中 `RUNNING` → 未開始 `SKIPPED`。
- history/live_turn/tests.rs：適配新 API，新增 `interrupted_batch_keeps_finished_results`。
- config/block/fence.rs：新增僅供測試的 `Fence::for_testing` 建構子。
- cli/tests/it/escape_stops_a_search.rs（新）：PTY 整合測試，搜尋大目錄時按 Esc，2 秒內回到輸入；對照為不按時會完成。

**驗收條件（設計 §7）：**
- `fence_applies_in_the_blocking_thread`：QUICK PASS（1 passed, 0 failed）
- `long_read_is_still_saved`：QUICK PASS（1 passed, 0 failed）— 設計 §7：超過輸出上限但能讀取 → 結果為摘錄並附存檔路徑，存檔內容完整；另加「拿掉 output_limit 帶入不會產生摘錄」與「超過 256 KB 報錯」。
- `interrupted_batch_keeps_finished_results`：QUICK PASS（1 passed, 0 failed）
- `escape_stops_a_search`：QUICK PASS（2 passed, 0 failed）— 搜尋大目錄時按 Esc，2 秒內回到輸入；不按時會完成。

**本機驗證：** 每個 commit 前 `cargo check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `module_lint` 皆通過；四項必過測試經 `quick_test.py` 在 GitHub runner QUICK PASS。

本 PR 不啟用並行，工具執行順序與畫面不變；SA-050 第 2 批（PR #1184）尚未合入，`read_fence` 附近若衝突由後合入者解。不合併、不直接執行 gh。
🤖 Generated with [Claude Code](https://claude.com/claude-code)
