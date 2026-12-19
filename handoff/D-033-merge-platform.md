**Task ID:** D-033
**PR:** #428 https://github.com/wusung/oh-my-moda/pull/428
**分支：** D-033-swe-20261889
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-033-swe-20261889
**Head：** 778af3f45d778df56f901d3336bd34671899e46d
**標題：** 模型 client 改用 connect/read 逾時，不再以 30 秒總時限切斷回應
**開立：** task_pr.py 2026-12-20 03:49:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-033
**分支：** D-033-swe-20261889
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-033-swe-20261889
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-033-swe-20261889.md

## git log --oneline main..HEAD
```
778af3f45 D-033: 模型 client 改用 connect/read 逾時，取代 80ddbf6ef 的 30 秒總時限
```

## 摘要
`AnthropicModel::new` 的 reqwest `.timeout(30s)`（80ddbf6ef）是總時限，切斷 30 秒以上的模型回應（SA-067 驗收 `ommd auto-mode critique` 四次 30 秒後失敗）。改用 `connect_timeout` 10s＋`read_timeout`（閒置）120s，不設總時限。

## 改動檔案與原因
- `oh-my-moda/crates/oh-my-moda-model/src/client_timeouts.rs`（新）：`ClientTimeouts`（常數＋理由、`OMMD_MODEL_CONNECT_TIMEOUT_SECS`／`OMMD_MODEL_READ_TIMEOUT_SECS` 覆寫）、`build_client`、錯誤訊息區分 connect timeout／read timeout。
- `oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs`：`new` → `with_timeouts(..., ClientTimeouts::from_env())`；send／body／stream 錯誤改經 `ClientTimeouts::describe*`；非逾時錯誤訊息格式不變。
- `oh-my-moda/crates/oh-my-moda-model/src/lib.rs`：登記 `client_timeouts` 模組並匯出 `ClientTimeouts`。
- `oh-my-moda/crates/oh-my-moda-model/tests/d033_client_timeouts.rs`（新）：本機假伺服器、注入 1s 閒置逾時：非串流／SSE 串流分段送達、總耗時 >2× 閒置逾時都成功；後端不回應時約 1s 後以 `read timeout` 錯誤失敗；預設值 10s／120s。
- `scripts/module-baseline.json`：`generate_with_events` 188 → 187（只下修）。

## 驗收條件
- AC-1：模型回應超過 30 秒時，`ommd auto-mode critique` 能取得回饋（qa 以 SA-067 的 critique 情境重測）。
- AC-2：後端完全不回應時，在 read_timeout 後以明確錯誤結束（測試 `silent_backend_fails_with_read_timeout_instead_of_hanging`）。
- AC-3：主對話串流超過 30 秒不被切斷（主對話走 `generate_with_events`；測試 `streaming_response_slower_than_read_timeout_in_total_is_not_cut`）。
- AC-4：cargo test 全通過。

## 驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：exit 0，77 個 test result 全 ok，合計 1294 passed / 0 failed
- 反向驗證：暫時加回 `.timeout(read)` 總時限，兩個長回應測試 FAIL（已還原）
- `module_lint.py`：OK

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #428 76cd3f112f08a40849cb5dc3d6227ffc2a5daedb（pr_merge.py）
