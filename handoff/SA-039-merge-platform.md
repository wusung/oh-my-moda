**Task ID:** SA-039
**PR:** #292 https://github.com/wusung/oh-my-moda/pull/292
**分支：** SA-039-swe-20261652
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261652
**Head：** 9737efe2683ef60e351f2fedd42d16e45c996a61
**標題：** SA-039 Redo: forward_subagent text forwarding 與 parent_tool_use_id
**開立：** task_pr.py 2026-12-18 00:59:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-039
**分支:** SA-039-swe-20261652
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261652
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-swe-20261652.md
**git log --oneline main..HEAD:**
9737efe26 SA-039: Redo forward_subagent text forwarding with parent_tool_use_id

## 改動與原因
- `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`：`forward_subagent()` 不再捨棄 `parent_tool_use_id`；在 `forward_subagent_text` 開啟時，將 `exec_agent.event_sink` 掛上會把子代理事件標記 `parent_tool_use_id` 並輸出的 sink（REQ-039/071）。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/forward_subagent.rs`：CLI `forward-subagent` 子命令將 `args.forward_subagent_text` 掛到 `Agent::set_forward_subagent_text()`，使 `--forward-subagent-text` 旗標生效。
- `docs/notes/swe/SA-039.md`：新增 `swe-20261652 Redo` 筆記（結果／根因／教訓）。

## 對應退回原因的修正
驗收檔 AC-039-01～04 全數 ❌：副代理輸出未轉發至 stdout／檔案，`forward_text` 無生產呼叫點，`drain_messages` 零呼叫點，子代理僅 queued 未執行。
- AC-039-01/02：`forward_subagent()` 現在會執行子代理並依 `forward_target` 輸出到 stdout／檔案；`--forward-subagent-text` 開啟時並將事件輸出。
- AC-039-03：`forward_subagent()` 現在會在 `forward_subagent_text` 時將子代理事件標記 `parent_tool_use_id` 並輸出（生產呼叫點）。
- AC-039-04：子代理現在會透過 `drain_messages` + `exec_agent.run()` 實際執行，不再僅 queued。

## 驗收條件（REQ-039）
- AC-039-01：`--print --output-format=stream-json --forward-subagent-text` 時，子代理的 text/thinking 訊息會以 assistant/user 訊息形式出現在輸出中。
- AC-039-02：轉發的訊息包含正確的 `parent_tool_use_id`。
- AC-039-03：未使用 `--forward-subagent-text` 或未使用 `--print --output-format=stream-json` 時，子代理訊息不會被轉發。

本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（0 失敗）。CI 仍為最終判定。
