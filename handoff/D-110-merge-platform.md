**Task ID:** D-110
**PR:** #915 https://github.com/wusung/oh-my-moda/pull/915
**分支：** D-110-swe-20262542
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-110-swe-20262542
**Head：** f08d29be0ca4621a9a244cb8bb938ada00933e15
**標題：** stream-json 在模型請求重試前送出 system/api_retry 事件
**開立：** task_pr.py 2026-12-28 10:33:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-110
**分支:** D-110-swe-20262542
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-110-swe-20262542
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-110-swe-20262542.md

`git log --oneline main..HEAD`:
f08d29be0 D-110: stream-json 在重試前送出 system/api_retry 事件（REQ-168 FR-168-29）

## 改了哪些檔與原因

REQ-168 FR-168-29：`--output-format stream-json` 在主對話模型請求決定重試、開始等待前，向 stdout 送一行 `system/api_retry` 事件並 flush，讓 SDK 與腳本看得到重試進度。

model crate（5 檔）：
- error.rs：`TransportError` 新增 `header_timeout: Option<Duration>`，標記「未收到回應標頭就讀取逾時」時的讀取逾時設定值。
- client_timeouts.rs：新增 `describe_request`，將讀取逾時設定值寫入 `header_timeout`；response.rs、moda.rs 的 `describe("request to", …)` 呼叫點改用 `describe_request`。
- retry/classify.rs：新增 `category(kind, err) -> (&'static str, Option<u16>)`（錯誤對應表：429→rate_limit、529→overloaded、一般 5xx→server_error、連線/read timeout/408→unknown；無 HTTP 回應時 error_status 為 null）與 `header_timeout(err)`。
- retry/notice.rs：`RetryNotice` 新增 `error`、`error_status`、`no_response: Option<NoResponse>` 欄位；`NoResponse { waited, retry_wait }`。
- retry.rs：匯出 `NoResponse`；引用 `category`、`header_timeout`；每次重試前記錄 `sent_at`/`waited`，並填入 `error`/`error_status`/`no_response`。

agent crate（3 檔 + 2 新檔）：
- lib.rs：`pub mod retry_event;`。
- retry_event.rs（新）：`emit(notice)` 在主對話請求開始等待重試時向 stdout 送 `system/api_retry` 事件並 flush；欄位 type/subtype/attempt/max_retries/retry_delay_ms/error_status/error/uuid/session_id；未收到標頭的讀取逾時多 no_response（waited_ms/retry_wait_ms）。僅主對話送出，subagent 與輔助呼叫不送。
- retry_notice.rs：`show()` 呼叫 `crate::retry_event::emit(notice)`；文件說明 stdout 改由 retry_event 負責。
- loop_/interrupted.rs：`generate_once` 以 `crate::retry_event::main_request(session, request)` 包裝主對話請求，僅 event_model 為 Some（主對話）時傳入 session id。

cli crate（3 檔 + 1 新檔）：
- commands/default.rs：`system/init` 印出後呼叫 `retry_event::enable()`。
- tests/it/d110_api_retry_event.rs（新）：AC-168-42～46，假端點腳本驗證事件順序、欄位、錯誤分類、no_response 條件、每次重試一個事件、text/json 輸出不變。
- tests/it/d106_retry_cli.rs：預期輸出序列加入 system/api_retry；測試說明更新。
- tests/it/sa012_output_format.rs：system 事件計數改為同時檢查 subtype == "init"。

docs：docs/usage.md 新增 system/api_retry 事件說明（--output-format stream-json v0.11.0 起，D-110）。

## 驗收條件

- AC-168-42（順序、欄位與值）：通過（d110_api_retry_event ac42）。
- AC-168-43（分類與狀態碼；事件不含 prompt/金鑰/回應本文）：通過（d110_api_retry_event ac43，含 SECRET 斷言）。
- AC-168-44（只有未收到標頭的讀取逾時才有 no_response）：通過（d110_api_retry_event ac44）。
- AC-168-45（每次重試一個事件；不可重試的錯誤沒有事件）：通過（d110_api_retry_event ac45）。
- AC-168-46（text 與 json 的 stdout 沒有事件）：通過（d110_api_retry_event ac46）。
- AC-168-47：由 ac43 的 SECRET 斷言覆蓋。
- AC-168-48（usage_limit）：屬 SA-168，不做。

## 測試結果

- cargo check --workspace --tests：通過（僅既有 warnings，無新錯誤）。
- cargo test -p oh-my-moda-agent retry_event：3 passed。
- cargo test -p oh-my-moda-cli --test it d110_api_retry_event：5 passed（ac42~ac46）。
- cargo test -p oh-my-moda-cli --test it d106_retry_cli：6 passed。
- cargo test -p oh-my-moda-cli --test it sa012_output_format：16 passed。
- cargo test -p oh-my-moda-model：77 passed；2 failed（d106 ac24 TLS 證書、d115 redirect，與 D-110 變更無關，推斷為 pre-existing）。
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 1111，baseline 未調高。

不包含 handoff/；不改 backlog／changelog；不用 git commit --amend、不 rebase、不 force push。

TASKPR OPEN
