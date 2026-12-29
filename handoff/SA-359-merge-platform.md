**Task ID:** SA-359
**PR:** #951 https://github.com/wusung/oh-my-moda/pull/951
**分支：** SA-359-swe-20262581
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-359-swe-20262581
**Head：** 23cd0564ccabac4657ed94c0fc20ae1f7a7c6c63
**標題：** SA-359: MCP 逾時、取消通知與健康檢查（批次 1b）
**開立：** task_pr.py 2026-12-29 08:52:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-359（批次 1b；批次 2～4 另開 PR，SA-359 尚未完成）
**分支：** SA-359-swe-20262581
**worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-359-swe-20262581
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-359-swe-20262581.md

**git log --oneline main..HEAD：**
```
23cd0564c SA-359: sa104 測試不等背景行程存活（只改測試）
c3619e33e SA-359: 修正兩個偶發失敗的測試（只改測試）
1319ad76b SA-359: URL 規則測試的目標比對用 reqwest 送出的形式
ef70fc200 SA-359: 連線次數只計 initialize，其餘檢查套用到每一個請求
29f5c537a SA-359: 連線次數的斷言只計 initialize
0afa6013e SA-359: 跨來源重新導向在沒有標頭時也不跟隨（FR-319-07）；文件同步
b76a33013 SA-359: d151 測試樁的 initialize 回傳協定版本
0bf4e8a80 SA-359: 健康檢查輸出去控制字元、非 2xx JSON-RPC 錯誤顯示 code 與 Server message、警告指向設定檔位置
59c09a06f Merge branch 'main' into SA-359-swe-20262581
15ad621f7 SA-359: MCP 健康檢查改用同一連線程式，並補 timeout 與取消的測試（批次 1b 第二段）
85d352bf0 SA-359: MCP 工具呼叫逾時、閒置上限與取消通知（批次 1b 第一段）
```

**改了哪些檔與原因：**
- `oh-my-moda-config/src/mcp.rs`：伺服器 `timeout` 欄位與驗證（≥1000、正整數，無效值忽略並警告一次，警告在 `McpServer::new` 印出）；`tool_timeout()`。
- `oh-my-moda-mcp/src/timeouts.rs`：`McpTimeouts.idle`，讀取 `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`（預設 5 分鐘，0 停用，1～999 以 1000 計）。
- `oh-my-moda-mcp/src/http.rs`、`http/idle.rs`、`http/cancel.rs`、`http/response.rs`：閒置上限（標頭等待與每段內容）；逾時、閒置或 future 被丟棄時送 `notifications/cancelled`（背景送出、有時間上限；shutdown 後與 initialize 不送）；`tools/call` 逾時訊息標示結果不明。
- `oh-my-moda-mcp/src/outcome.rs`：結果不明說明，HTTP 與 stdio 共用。stdio 逾時也加上說明。
- `oh-my-moda-mcp/src/server_error.rs`：有型別錯誤 `McpServerError`（Unauthorized、RpcError、HttpStatus），顯示文字與原訊息相同。
- `oh-my-moda-mcp/src/client.rs`：伺服器 `timeout` 只套用於 `tools/call`，優先於 `MCP_TOOL_TIMEOUT`。
- `oh-my-moda-cli/src/commands/mcp/health.rs`（與 `list.rs`、`get.rs`、`server_message.rs`）：健康檢查改用 `McpClient::connect`，5 秒上限，成功後關閉；依有型別錯誤分類；不可達原因去控制字元。
- `oh-my-moda-cli/src/commands/mcp/config.rs`、`session_load.rs`：保留 `timeout`（含無效值），會話與健檢都帶入。
- 測試：mcp crate `tests/it/sa359_mcp_timeouts.rs`；CLI `tests/it/sa359_mcp_health.rs`、`sa359_mcp_timeout.rs`；`health/tests.rs`、`commands/mcp/tests.rs`；既有測試 `d116_subprocess_env.rs`、`d151_*`、`d114_mcp_env.rs`、`d207_mcp_server_type.rs`（測試樁改為完成交握，連線次數只計 initialize，其餘檢查套用到每一個請求）。
- `docs/usage.md`：MCP 逾時表（`timeout`、`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`）、健康檢查判定、重新導向政策（v0.12.0 起）。

**順帶修正偶發失敗的測試（只改測試，不改產品碼）：**
- `c3619e33e`：`oh-my-moda-cli/tests/it/sa047_remote_control_reply.rs` 的 `Fixture::start` 先綁埠 0 取空埠再放掉，中間被別的測試搶走（`Address already in use`），等待迴圈連到別人的監聽。改為本測試專屬的迴路位址 `127.a.b.c` 取空埠；等待迴圈每次先檢查伺服器行程是否已結束。`oh-my-moda-config/src/permission/protected/tests/real_shell.rs`：暫存目錄的隨機後綴可能含 `rm`，`sudo` 的完整路徑寫進命令。檢查前去掉 sudo 路徑；檢查本身保留，未放寬。
- `23cd0564c`：`oh-my-moda-cli/tests/it/sa104_background_flow.rs` 的 `start_detached` 等「紀錄出現且行程仍存活」；`Env::echo` 的背景行程回覆後立刻結束，可能在兩次檢查之間就結束而逾時。只需要行程已結束的測試改用 `start_bg`（只等 `--bg` 返回）；`wait_for` 加 `#[track_caller]`。

**行為變更（v0.12.0 起）：**
1. `mcp list`／`mcp get` 的 stdio 伺服器須完成交握（initialize 與 notifications/initialized）才算可達；健康檢查每次連線送出兩個 POST。
2. HTML 回應、401、無 `Authorization` 的 403 → `需要登入（HTTP 401）`，並說明可在 `headers` 設定 `Authorization`；已設定 `Authorization` 仍被拒 → 說明設定的標頭被拒（不顯示設定值）。不叫使用者執行 `mcp login`。
3. 非 2xx 的 JSON-RPC 錯誤（例如 400）顯示 `code` 與 `Server message`。
4. 重新導向：健康檢查與會話一律只跟隨同來源的 307、308，不論有沒有 `headers`；跨來源不跟隨（FR-319-07）。
5. 工具呼叫總時間：伺服器 `timeout` → `MCP_TOOL_TIMEOUT` → 10 分鐘；閒置上限預設 5 分鐘。

**受影響的驗收腳本（只列出，未修改）：** `tests/acceptance/SA-131.sh`（401／403／200 健檢期望）、`SA-086.sh:53`（健檢連線對照）、`D-207.sh:189-194`（stdio 健檢語意）、`D-151.sh:28`（健檢收 500）、`D-116.sh:118-147`（健檢子程序環境）。

**驗收條件（交接單 AC）與對應測試：**
- AC-319-09（FR-09）：`sa359_mcp_timeouts.rs` 的 `server_timeout_aborts_sends_one_cancel_and_says_outcome_unknown`、`env_tool_timeout_applies_without_server_timeout`、`idle_limit_aborts_when_no_response_arrives`、`idle_limit_aborts_when_headers_arrive_but_no_content`、`progress_notifications_keep_a_call_alive_past_the_idle_limit`、`header_wait_is_bounded_only_by_the_idle_limit`（標頭等待 2 秒、閒置 3 秒；未實際等 70 秒，程式無固定 60 秒上限）、`dropping_an_in_flight_call_sends_a_cancel`、`completed_calls_send_no_cancel`、`shutdown_during_a_call_sends_no_cancel`、`shutdown_then_drop_of_a_started_call_sends_no_cancel`、`idle_limit_is_raised_to_a_longer_server_timeout`、`stdio_tool_timeout_names_the_outcome_and_the_server_setting`。
- AC-319-13（FR-13）：`sa359_mcp_health.rs`（正常、HTML、401 有／無 Authorization、JSON-RPC 錯誤、400 JSON-RPC 與純文字對照、逾時、未核准不連線、stdio 常駐可達且子行程不殘留、stderr 終端控制序列去除）；`sa359_mcp_timeout.rs`（會話 timeout 2 秒生效並寫明來源、無效值警告一次並指向設定檔）。
- 假金鑰不出現在輸出：`sa359_mcp_health.rs` 的 `rejected_configured_authorization_never_shows_its_value`；d151 與 d116 既有檢查不放寬。

**本機檢查：** `module_lint` OK；`quick_test check` 通過（mcp、config、agent、cli）。

**GitHub 測試：**
- 最終 head `23cd0564c`：`oh-my-moda-cli sa104_` → PASS（4 passed）https://github.com/wusung/oh-my-moda/actions/runs/52420176324
- 前一個 head `c3619e33e`：`oh-my-moda-cli sa047_` → PASS（9 passed）https://github.com/wusung/oh-my-moda/actions/runs/52417694980；`oh-my-moda-config --lib real_shell` → PASS（2 passed）https://github.com/wusung/oh-my-moda/actions/runs/52417965170
- 功能 head `1319ad76b`（之後只有上面三個測試檔）：
  - `oh-my-moda-cli d151_` → PASS（24 passed）https://github.com/wusung/oh-my-moda/actions/runs/52413686925
  - `oh-my-moda-cli d114_` → PASS（63 passed）https://github.com/wusung/oh-my-moda/actions/runs/52413910195
  - `oh-my-moda-cli d207_` → PASS（8 passed）https://github.com/wusung/oh-my-moda/actions/runs/52414951621
  - `oh-my-moda-cli mcp` → PASS（174 passed）https://github.com/wusung/oh-my-moda/actions/runs/52415193247
- 在 `0afa6013e` 跑的（之後 mcp crate 與 config 的程式碼沒有變動，只改 cli 測試）：
  - `oh-my-moda-mcp mcp` → PASS（41 passed）https://github.com/wusung/oh-my-moda/actions/runs/52410365820
  - `oh-my-moda-config --lib mcp` → PASS（87 passed）https://github.com/wusung/oh-my-moda/actions/runs/52410556036
  - `oh-my-moda-cli d116_` → PASS（10 passed）https://github.com/wusung/oh-my-moda/actions/runs/52411307693
- 更早的 head 上 PASS 的其他組別（`oh-my-moda-agent mcp` 10、`oh-my-moda-cli sa359_` 20、`d207_` 8、`d053_` 13、`d113_` 33、`d114_` 63、`d145_` 68、`d179_` 11、`d245_` 17）見交接單。

**CI 紀錄：** PR #951 在 `1319ad76b` 的 CI（run 52415558550）有 2 項既有測試偶發失敗（sa047、real_shell，見上）；在 `c3619e33e` 的 CI（run 52418235665）有 1 項既有測試偶發失敗（`sa104_background_flow::the_supervisor_registers_its_working_directory`，見上）。三項均已修正，其餘測試通過。

**純文件：** 否　**純設定：** 否　**大量刪除：** 否（crates 淨增約 710 行）

**已合入：** PR #951 737315d10d947e2982e13503ef05d0f9723e909c（pr_merge.py）
