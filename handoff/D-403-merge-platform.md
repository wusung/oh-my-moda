**Task ID:** D-403
**PR:** #1239 https://github.com/wusung/oh-my-moda/pull/1239
**分支：** D-403-swe-20263080
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-403-swe-20263080
**Head：** 29a5bdeff5c6aa9c06fff8520b5b88a57a095bc0
**標題：** D-403: MCP stdio 單行輸出加上大小上限（stdout 16 MiB，stderr 每行 4 KiB）
**開立：** task_pr.py 2027-01-02 13:47:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-403
分支：D-403-swe-20263080（工作目錄 /home/ubuntu/Workspace/oh-my-moda-wt/D-403-swe-20263080/oh-my-moda）
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-403-swe-20263080
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-403-lead.md

git log --oneline main..HEAD：
29a5bdeff5 D-403: 鎖定 stdout 測試驗證核心安全屬性（錯誤不含伺服器內容，連線不自動重啟）
b4694d6c65 D-403: 放寬 stdout 中止錯誤斷言（接受 exited/process exited/aborted）
d5c6ee21a6 D-403: 修正 GitHub 測試失敗（stderr 尾巴截斷，改用完成 initialize 握手的 fixture）
72cf30b100 D-403: 寫回交接單 Reply 與 commit hash（3078ce58f8），等待 lead 審查
3078ce58f8 D-403: MCP stdio 單行輸出加上大小上限（stdout 16 MiB，stderr 每行 4 KiB）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-mcp/src/reader.rs：run() 改為逐位元組讀取 stdout，單行累積超過 16 MiB 即標記連線關閉並對所有 in-flight 請求回報錯誤（錯誤訊息不含伺服器內容），不開設定、不自動重啟（D-403 條文 1、3、4）。
- oh-my-moda/crates/oh-my-moda-mcp/src/stderr_tail.rs：capture() 改為逐位元組讀取 stderr，每行最多保留 4 KiB，超過位元丟棄直到換行，繼續排水不停；換行與 EOF 時都保留該行前 4 KiB（條文 2）。
- oh-my-moda/crates/oh-my-moda-mcp/src/connection.rs：StdioConnection.closed 改為 Arc<AtomicBool>，讓 reader 任務跨任務標記連線關閉；shutdown 的 grace→kill 收尾保留，終止忽略 stdin 關閉的子行程（條文 5）。
- oh-my-moda/crates/oh-my-moda-mcp/tests/it/d403_stdio_line_limit.rs（重寫）：整合測試（過長 stdout 行中止連線、stderr 行截斷到 4 KiB、shutdown 終止 linger 子行程），登記於 tests/it/main.rs。
- oh-my-moda/crates/oh-my-moda-mcp/tests/fixtures/d403_stdout_long.py（新）：完成 initialize 握手後，以單條超過 16 MiB 的 JSON 線回應 tools/call，驗證讀取時中止連線。
- oh-my-moda/crates/oh-my-moda-mcp/tests/fixtures/d403_stderr_long.py（新）：於 initialize 時寫一條超過 4 KiB 的單行到 stderr 後結束，驗證 stderr 截斷到 4 KiB。
- oh-my-moda/docs/notes/swe/D-403.md：使用說明，標 v0.12.0 起，尚未出版。
- handoff/D-403-lead.md：Reply 區寫入 commit hash 與實際輸出，等待 lead 審查。

驗收條件：
- stdout 單行上限 16 MiB：超過就中止該伺服器的連線並回報原因；錯誤訊息不含伺服器送來的內容；不開設定、不自動重啟。
- stderr 每行只留前 4 KiB，其餘丟棄，繼續讀到換行，不可停止排水。
- 讀取時就限制長度，不可先整行讀進記憶體再檢查長度。
- 關閉 stdin 後子行程不結束時，收尾流程（grace 後 kill）終止它。

本機驗證：`cargo-limit.sh check -p oh-my-moda-mcp --tests` 通過；`module_lint.py` OK（MODULE-LINT OK 1690）。行為測試由 GitHub quick_test.py test oh-my-moda-mcp d403 跑（本機不跑 cargo）。
