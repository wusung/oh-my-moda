**Task ID:** D-106
**PR:** #600 https://github.com/wusung/oh-my-moda/pull/600
**分支：** D-106-swe-20262205
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-106-swe-20262205
**Head：** a20f42a8264f5a648e79ab00eac85e514e0bc286
**標題：** D-106: 模型請求預設重試（429、5xx、連線錯誤）
**開立：** task_pr.py 2026-12-22 20:03:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
實作 REQ-168 B 節（FR-168-16～25，workflow `agent()` 除外）：模型請求遇 429、408、5xx、連線錯誤預設重試最多 10 次，read timeout 重試 1 次；anthropic 與 moda 共用 `oh-my-moda-model::retry`。不含 A 節 watchdog 與 C 節 FR-168-26～29。

刪除的 `anthropic/retry.rs` 與其測試由新的 `retry/` 模組取代。

### 測試結果

| 檢查 | 結果 |
|---|---|
| 修正前 AC-01／18／20 測試 | 11 個全失敗（429、500、502、504、連線重置，各兩條路徑；AC-18 為 `left 1, right 11`） |
| `cargo check --workspace --tests` | 通過（commit 前最後狀態） |
| `cargo test --workspace --no-fail-fast`，分兩組並行 | 不含 cli 1194 passed；cli 863 passed、1 ignored（既有 `test_download_startup_file`）；0 failed |
| 上列完整測試之後的改動 | 只有文件與 `empty_response.rs` 一行註解；commit 後重跑 model crate，0 failed |
| `module_lint.py` | `MODULE-LINT OK 532` |
| clippy | 未跑，由 CI 判定 |

### AC 對應

測試檔：model `tests/d106_default_retry.rs`、agent `tests/d106_fallback_retry.rs`、cli `tests/d106_retry_cli.rs`，其餘為單元測試。

| AC-168 | 測試 |
|---|---|
| 01 | `ac01_429_once_then_success` |
| 18 | `ac18_retry_count_default_override_and_cap` |
| 19 | `ac19_retry_after` |
| 20 | `ac20_5xx_and_connection_reset_then_success`、`ac20_truncated_json_body_then_success`、`ac20_connection_refused_is_retried` |
| 21 | `ac21_read_timeout_is_retried_once` |
| 22 | `ac22_no_retry_after_text_or_tool_use`（部分，見「未達成」） |
| 23 | `ac23_thinking_only_is_retried_at_most_twice`（部分，見「未達成」） |
| 24 | `ac24_client_errors_and_should_retry_false_are_not_retried`、`ac24_unparseable_2xx_is_not_retried`、`ac24_tls_certificate_failure_is_not_retried` |
| 25 | `ac25_exhausted_quota_is_not_retried` |
| 26 | `ac26_backoff_sequence_with_jitter` |
| 27 | `ac27_survives_30s_cooldown` |
| 28 | `ac28_print_notice_goes_to_stderr_only`、`ac28_ac29_interactive_notice_and_interrupt` |
| 29 | `ac29_print_wait_is_interruptible`、`ac28_ac29_interactive_notice_and_interrupt`（Ctrl+C 與 Esc）、`goal_evaluation_wait_is_interruptible` |
| 30 | `ac30_exhausted_error_keeps_type_and_message`、`ac30_exhausted_429_exits_nonzero_without_fallback`、`persistent_529_switches_after_three_requests`、`persistent_overloaded_event_switches_after_three_requests`、`last_model_in_chain_uses_full_retries`、`persistent_429_never_reaches_fallback`、既有 `fallback_not_triggered_on_429` |
| 31 | 01、18～21、24～26 的測試以 `PATHS` 跑 anthropic 與 moda 兩條路徑 |
| NFR-168-03 | `invalid_max_retries_fails_at_startup`、`max_retries_default_cap_and_invalid` |

### 未達成／只驗到一部分

- AC-22「工具不重複執行」、AC-23「畫面無重複 thinking」只在 model 層驗證（請求數、最終內容），沒有端對端測試。
- `--include-partial-messages` 的 stream-json：thinking 後重試時，已送出的 thinking 事件收不回，之後會再出現一個 `message_start`。

### 「連不上」的測試

- 會送模型請求，已加 `CLAUDE_CODE_MAX_RETRIES=1`：`boot1_model.rs::print_unreachable_endpoint_fails_cleanly`、`sa012_output_format.rs::sa012_json_error_unreachable_endpoint`（隨機 port 屬 D-107，未動）。
- 用到連不上的位址但沒有因此變慢，未改（皆在 cli `tests/`）：`sa016_debug`、`remote_control_client`、`boot1_default_interactive`、`sa073_max_tokens_invalid`、`session_retention`、`session_retention_startup`、`session_name`、`sa096_statusline`、`boot1b_model`、`resume`、`sa102_install`、`sa184_ommd_naming`、`doctor`。

### 行為變更

- moda 路徑原本沒有逾時；為了 AC-21，現在套用與 anthropic 相同的連線 10 秒／讀取 120 秒。它不是串流，生成超過 120 秒會逾時，重試 1 次後失敗；可用 `OMMD_MODEL_READ_TIMEOUT_SECS` 放寬。
- 輸出前的串流 `overloaded_error`／`api_error` 現在也會切 fallback，原本只有 HTTP 5xx 會。
- `/goal` 評估請求原本不能中斷，已補上，否則重試等待時無法取消。
- DNS 錯誤不分暫時或永久，一律重試。`CLAUDE_CODE_MAX_RETRIES` 為空字串時視為未設定。
- 分類器仍受既有 30 秒總時限約束。
- `d048_stream_errors.rs` 有兩個測試依新規格修改：500 改為重試後成功；HTTP 200 內含 `api_error` 改為 3 個請求。
- `docs/usage.md` 已更新重試說明。

### 待 lead 裁決

1. **驗收腳本要更新，否則 qa 會誤判。** 本單未改，也未實跑；以下由讀腳本得出（在 `oh-my-moda/tests/acceptance/`）：
   - `D-048.sh` 5b／5c：斷言持續 overloaded 為 3 個請求、單次 `timeout 60`；新規格是 11 個請求、約 160～200 秒，會 FAIL。
   - `D-021.sh`：註解假設 500 立即切換，現在先重試 2 次（約 1.5 秒以上）。
   - `SA-110.sh`、`SA-133.sh`（1b）、`SA-180.sh`（AC-180-04）：stub 回 429／5xx，會變慢，可能逾時或結果不同。
   - 建議：D-048 依新規格改請求數；其餘不測重試的情境加 `CLAUDE_CODE_MAX_RETRIES=1`。
2. moda 路徑 120 秒讀取逾時是否可接受。建議維持，與 anthropic 一致，且 AC-31 要求兩條路徑都通過 AC-21。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #600 d9b771f157862d96fc17a6b6cde70ecc16c9804e（pr_merge.py）

**已合入：** PR #600 d9b771f157862d96fc17a6b6cde70ecc16c9804e（pr_merge.py）
