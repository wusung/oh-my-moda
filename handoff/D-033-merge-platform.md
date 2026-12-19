**Task ID:** D-033
**PR:** #428 https://github.com/wusung/oh-my-moda/pull/428
**分支：** D-033-swe-20261889
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-033-swe-20261889
**Head：** 778af3f45d778df56f901d3336bd34671899e46d
**標題：** 模型 client 改用 connect/read 逾時，不再以 30 秒總時限切斷回應
**開立：** task_pr.py 2026-12-20 03:47:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
D-033：`AnthropicModel::new` 的 reqwest `.timeout(30s)`（80ddbf6ef）是總時限，切斷 30 秒以上的模型回應（SA-067 驗收 `ommd auto-mode critique` 四次 30 秒後失敗）。改用 `connect_timeout` 10s＋`read_timeout`（閒置）120s。

## 改動
- `crates/oh-my-moda-model/src/client_timeouts.rs`（新）：`ClientTimeouts`（常數＋理由、`OMMD_MODEL_CONNECT_TIMEOUT_SECS`／`OMMD_MODEL_READ_TIMEOUT_SECS` 覆寫）、`build_client`、錯誤訊息區分 connect timeout／read timeout。
- `anthropic.rs`：`new` → `with_timeouts(..., ClientTimeouts::from_env())`；send／body／stream 錯誤改經 `ClientTimeouts::describe*`；非逾時錯誤訊息格式不變。
- `tests/d033_client_timeouts.rs`（新）：本機假伺服器、注入 1s 閒置逾時：
  - 非串流回應分段送達、總耗時 >2× 閒置逾時 → 成功
  - SSE 串流分段送達、總耗時 >2× 閒置逾時 → 不被切斷
  - 後端接受連線但不回應 → 約 1s 後以 `read timeout` 錯誤失敗，不無限等待
- `scripts/module-baseline.json`：`generate_with_events` 188 → 187（只下修）。

## 驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：exit 0，77 個 test result 全 ok，合計 1294 passed / 0 failed
- 反向驗證：暫時加回 `.timeout(read)` 總時限，兩個長回應測試 FAIL（已還原）
- `module_lint.py`：OK

🤖 Generated with [Claude Code](https://claude.com/claude-code)
