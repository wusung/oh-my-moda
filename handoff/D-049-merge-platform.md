**Task ID:** D-049
**PR:** #482 https://github.com/wusung/oh-my-moda/pull/482
**分支：** D-049-swe-20261945
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-049-swe-20261945
**Head：** daf6d1535028fb8edb783add36d6d59c5f7b2f1f
**標題：** D-049: -p 文字模式與 critique 改走串流，避免長生成逾時
**開立：** task_pr.py 2026-12-20 10:53:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
非串流 `AnthropicModel::generate()` 在生成超過 read_timeout（120 秒，D-033）時，等回應標頭期間即被切斷（docs/acceptance/D-033.md 第 18 行：`-p --max-tokens 16000` 121 秒 read timeout、stdout 0 bytes）。`-p` 文字模式、auto-mode critique 等都走此路徑；Claude Code 一律以串流呼叫 API。

## 修法（model 層，呼叫端介面不變）
- `AnthropicModel::generate()` 改為 `generate_with_events(prompt, tools, &mut |_| {})`：一律送 `stream: true`，累積完整結果後回傳。D-048 的 error 事件、`stop_reason=max_tokens`、截斷串流、overloaded 重試全部沿用同一段程式，不重複實作。
- read_timeout 數值不變：語意變為「串流事件間隔超過 120 秒才逾時」。
- 新檔 `anthropic/json_body.rs`：串流請求若收到 `application/json` 本體（後端／代理忽略 stream），改以既有 `parse_message` 解析（D-048 錯誤處理同樣生效）；既有 JSON stub 測試因此不需改。
- 移除不再使用的 `request_once`、`RetryPolicy::run`。anthropic.rs 591 → 573 行。

## 呼叫點清單與處置（`rg -n "\.generate\(|generate_with_events|critique" crates --type rust | rg -v /tests/`）
| 呼叫點 | 處置 |
|---|---|
| cli `commands/auto_mode/critique.rs:53` `model.generate` | model 層改動後自動走串流 |
| agent `loop_.rs:1156`（無 event sink：`-p` 文字模式／互動） | 同上 |
| agent `code_review/fix.rs:52`、`code_review/engine.rs:131,163` | 同上 |
| agent `classifier.rs:218`、`goal.rs:318` | 同上 |
| agent `loop_.rs:1149`（有 sink，`--output-format json/stream-json`） | 原本即串流，不變 |
| `loop_/mcp_permission.rs`、各 `tests.rs` 內的 wrapper model | 委派內層 model，不變 |
| `ModaModel`（moda.rs，OpenAI 格式） | 正式 CLI 路徑不使用（僅 examples／測試），不在本單範圍 |

## 測試
- `crates/oh-my-moda-model/tests/d049_long_generation_streaming.rs`（read_timeout 1 秒，stub 依請求是否 `"stream":true` 回 SSE 或延遲 JSON）：
  - (a) 事件間隔 300ms、總時長 > 2 秒，`generate()` 回完整文字，且請求含 `"stream":true`
  - (b) 串流中途 `error` 事件 → Err（含 `api_error`／訊息）
  - (c) 事件間隔 2 秒 > read_timeout → `read timeout` 錯誤
- `crates/oh-my-moda-cli/tests/d049_print_text_streaming.rs`：`ommd -p`（無 --output-format）、`OMMD_MODEL_READ_TIMEOUT_SECS=1`、沙盒 HOME、假 token，總時長 > 2 秒仍 exit 0 並輸出完整文字。
- 舊碼（僅還原 src、保留新測試）FAIL 證據：
  - `a_generate_streams_long_generation_past_read_timeout ... FAILED`：`request to 127.0.0.1 failed: read timeout, no data for 1s (OMMD_MODEL_READ_TIMEOUT_SECS)`
  - `b_mid_stream_error_event_is_err ... FAILED`（舊碼走非串流同樣逾時）
  - `print_text_mode_long_generation_streams_past_read_timeout ... FAILED`：`ommd: request to 127.0.0.1 failed: read timeout, no data for 1s`
  - (c) 舊碼亦 PASS（逾時行為本來就存在，作為不退化檢查）
- 本機：`cargo check --workspace --tests` OK；`cargo test --workspace --no-fail-fast` passed 1496／failed 2，失敗僅 `d018_input_echo` pty 平行偶發，`--test-threads=1` 單獨重跑 4/4 通過；d033（4）、d048（19）全通過；`module_lint.py` → `MODULE-LINT OK 386`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #482 d6ddb934a1a0fdb4cb04256455fdb4646da5720d（pr_merge.py）
