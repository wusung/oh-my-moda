**Task ID:** D-048
**PR:** #457 https://github.com/wusung/oh-my-moda/pull/457
**分支：** D-048-swe-20261914
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-048-swe-20261914
**Head：** ee8309c9c827fd51e29488ce86b44d3c6c287d0b
**標題：** D-048: 串流錯誤不再被吞（error 事件／截斷／空回應）
**開立：** task_pr.py 2026-12-20 08:52:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-048（defect，High，v0.8.0 線）
**分支：** D-048-swe-20261914
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-048-swe-20261914
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-048-swe-20261914.md；修正輪 handoff/D-048-swe-20261921.md、handoff/D-048-swe-20261924.md

## 本次修正（退回：與 main 衝突，head b1d67a4fa，handoff/D-048-verify-fail.md）
- `git merge main`（不 rebase）。衝突一處：`crates/oh-my-moda-model/src/lib.rs` mod 清單，本分支 `pub mod stop_reason;` 與 main（SA-261）`pub mod tls;` 兩者保留，維持字母序。
- 核對 `git diff HEAD...main`：main 未改 `model/src/anthropic.rs`（本分支拆出 sse／response／retry 的來源檔），無隱性衝突。
- `scripts/module-baseline.json`：自動合併，loop_.rs 基準 1278＝實際行數。
- 筆記：`docs/notes/swe/D-048.md`。

## Commits（main..HEAD）
```
ee8309c9c D-048: merge main 解衝突（model lib.rs mod 清單保留 stop_reason／tls）
b1d67a4fa D-048: merge main 解衝突（loop_.rs mod 清單保留 empty_response／max_turns；loop_.rs 基準 1278）
1b89d9ce8 D-048: 串流 error 事件與截斷回報錯誤、overloaded 重試、空回應不靜默結束
```

## 原改動（1b89d9ce8）
- `model/src/anthropic/sse.rs`（新）：SSE 解析自 generate_with_events 移出；`type=error` → Err `API error (<type>): <message>`；無 message_stop → Err；stop_reason=max_tokens → Err。
- `model/src/anthropic/response.rs`（新）：非串流請求＋共用 send()；HTTP 200 error 本體 → Err；max_tokens → Err。
- `model/src/anthropic/retry.rs`（新）：overloaded_error（尚未輸出前）、HTTP 529／503 最多重試 2 次（1s、2s）。
- `model/src/anthropic/sse_error.rs`、`model/src/stop_reason.rs`（新）、`traits.rs`：Usage 新增 stop_reason。
- `agent/src/loop_/empty_response.rs`（新）：text 與 tool_calls 皆空 → Err `model returned an empty response (...)`。
- `agent/src/history.rs`：messages.jsonl assistant 行附 stop_reason／usage。
- `cli/src/commands/auto_mode/critique.rs`：預設 max_tokens 16384，空回覆非 0。
- `cli/tests/session.rs`：d008 mock 回應腳本與請求紀錄分開。

## 驗收條件（沿用原 PR）
- 串流 `type=error` 事件、無 message_stop 截斷、stop_reason=max_tokens 皆回報錯誤，不靜默結束。
- overloaded／529／503 有限重試；其他錯誤與空回應不重試。
- 空回應（text 與 tool_calls 皆空）回報錯誤並附 stop_reason／usage。

## 測試證據（merge 後，head ee8309c9c）
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：exit 0；100 個 test result 全部 0 failed（最後一行 `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`）。
- `module_lint.py --base main`：MODULE-LINT OK 378。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #457 8b07f08b25d00ef56223d7bcde88be8bd196dce2（pr_merge.py）
