**Task ID:** D-110
**PR:** #915 https://github.com/wusung/oh-my-moda/pull/915
**分支：** D-110-swe-20262542
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-110-swe-20262542
**Head：** f08d29be0ca4621a9a244cb8bb938ada00933e15
**標題：** D-110: stream-json 在重試前送出 system/api_retry 事件
**開立：** task_pr.py 2026-12-28 10:34:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-110: stream-json 在重試前送出 system/api_retry 事件（REQ-168 FR-168-29）

## 摘要
在 `--output-format stream-json` 模式下，主對話的模型請求每次決定重試後、開始等待前，向 stdout 送出一行 `system/api_retry` 事件，讓 SDK 與腳本看得到重試進度。

## 變更
- `crates/oh-my-moda-model/src/error.rs`：`TransportError` 新增 `header_timeout` 欄位
- `crates/oh-my-moda-model/src/client_timeouts.rs`：新增 `describe_request()`，把 `header_timeout` 填入 TransportError
- `crates/oh-my-moda-model/src/anthropic/sse_error.rs`、`response.rs`、`moda.rs`：改用 `describe_request()`
- `crates/oh-my-moda-model/src/retry/notice.rs`：`RetryNotice` 新增 `error`、`error_status`、`no_response`
- `crates/oh-my-moda-model/src/retry/classify.rs`：新增 `category()`、`header_timeout()`
- `crates/oh-my-moda-model/src/retry.rs`：`run()` 送出完整的 `RetryNotice`
- `crates/oh-my-moda-agent/src/retry_event.rs`（新）：`enable()`、`main_request()`、`emit()`；`tokio::task_local!` 的 `MAIN_SESSION` 僅標記主對話
- `crates/oh-my-moda-agent/src/lib.rs`、`retry_notice.rs`、`loop_/interrupted.rs`：串接事件送出
- `crates/oh-my-moda-cli/src/commands/default.rs`：印出 `system/init` 後呼叫 `enable()`
- `docs/usage.md`：補充 `api_retry` 事件說明
- `docs/notes/swe/D-110.md`（新）：任務記錄

## 測試
- `cargo test -p oh-my-moda-model retry`：33 通過
- `cargo test -p oh-my-moda-agent retry_event retry_notice`：4 通過
- `cargo test -p oh-my-moda-cli --test it d110_api_retry_event d106_retry_cli sa012_output_format`：27 通過
- `module_lint.py`：OK，baseline 未調高

## 驗收對照
| AC | 內容 |
|---|---|
| AC-168-42 | 事件內容、順序、欄位與值（ac42） |
| AC-168-43 | `error`/`error_status` 分類（ac43） |
| AC-168-44 | `no_response` 僅在未收標頭前逾時（ac44） |
| AC-168-45 | 每次重試一個事件；不可重試無事件（ac45） |
| AC-168-46 | text/json 輸出不變（ac46） |
| AC-168-47 | 無 prompt/金鑰/回應本文；subagent 無事件（ac43、only_main_requests_have_a_session） |

未做：`usage_limit`（SA-168）、subagent 重試進度（D-111）。
TASKPR OPEN

**已合入：** PR #915 0bffea841bbfa0c6e6d938e3ee714f3ec08e444a（pr_merge.py）
