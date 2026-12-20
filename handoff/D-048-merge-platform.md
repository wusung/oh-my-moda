**Task ID:** D-048
**PR:** #457 https://github.com/wusung/oh-my-moda/pull/457
**分支：** D-048-swe-20261914
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-048-swe-20261914
**Head：** 1b89d9ce8b6e58c5fe5de5ade927bcabe01404d8
**標題：** D-048: 串流錯誤不再被吞（error 事件／截斷／空回應）
**開立：** task_pr.py 2026-12-20 08:21:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-048（defect，High，v0.8.0 線）
**分支：** D-048-swe-20261914（基底 fe0129124）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-048-swe-20261914
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-048-swe-20261914.md

## Commits（fe0129124..HEAD）
```
1b89d9ce8 D-048: 串流 error 事件與截斷回報錯誤、overloaded 重試、空回應不靜默結束
```

## 改動檔與原因
- `model/src/anthropic/sse.rs`（新）：SSE 解析自 generate_with_events 閉包移出（該函式在基準內不得變大）；`type=error` → Err `API error (<type>): <message>`；無 message_stop → Err；stop_reason=max_tokens → Err。
- `model/src/anthropic/response.rs`（新）：非串流單次請求＋共用 send()；HTTP 200 error 本體 → Err；stop_reason=max_tokens → Err。互動模式與 `-p` text 走這條（ommd-watch 空 ● 的路徑）。
- `model/src/anthropic/retry.rs`（新）＋tests：overloaded_error（尚未輸出前）、HTTP 529／503 最多重試 2 次（1s、2s），其他錯誤與空回應不重試。
- `model/src/anthropic/sse_error.rs`（新）：StreamApiError、MaxTokensError、截斷錯誤。
- `model/src/stop_reason.rs`（新）、`traits.rs`：Usage 新增 stop_reason。
- `model/src/anthropic.rs`：只改呼叫處、retry／default_max_tokens 欄位；780→約 590 行。
- `agent/src/loop_/empty_response.rs`（新）、`loop_.rs`：text 與 tool_calls 皆空 → Err `model returned an empty response (stop_reason=…, input_tokens=…, output_tokens=…)`；loop_.rs 1368→1359。
- `agent/src/history.rs`：messages.jsonl assistant 行附 stop_reason／usage（對齊 Claude Code transcript）。
- `cli/src/commands/auto_mode/critique.rs`：預設 max_tokens 16384（--max-tokens 優先），空回覆非 0。
- `cli/tests/session.rs`：d008 mock 的回應腳本與請求紀錄共用同一 Vec（回空回應），改為分開。
- `scripts/module-baseline.json`：下修（generate_with_events 移出、loop_.rs 1359）。

## 測試證據
- 修改前（暫時還原 HEAD 版原始檔實跑）：model d048 `3 passed; 11 failed`、max_tokens `2 passed; 2 failed`、agent d048 `2 passed; 3 failed`。
- 修改後：model d048 `19 passed; 0 failed`、agent d048 `7 passed; 0 failed`、d033 `4 passed`。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 失敗僅 tool::todo（D-039 已知）與 plugin::install（間歇，單獨 9 passed，未改該模組）。
- `module_lint.py --base fe0129124`：MODULE-LINT OK 362。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
