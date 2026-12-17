**Task ID:** SA-039
**PR:** #292 https://github.com/wusung/oh-my-moda/pull/292
**分支：** SA-039-swe-20261652
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261652
**Head：** d7cb74873a01d3a3d0176122849e8a84dcc856ab
**標題：** forward_subagent 文字轉發：event_sink 不再以 parent_tool_use_id 為門檻
**開立：** task_pr.py 2026-12-18 02:11:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-039
**分支:** SA-039-swe-20261652
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261652

本次修正與原因：
PR #292 被 review agent 退回（handoff/SA-039-verify-fail.md，分類：實作缺陷），且 CI lint 失敗（run 50118039166）：`forward_subagent()` 的 `event_sink` 僅在 `parent_tool_use_id` 為 `Some` 時安裝，但全部呼叫端皆傳入 `None`，`--forward-subagent-text` 開啟後不會實際輸出任何子代理事件，AC-039-01／02 未達成；另 `args.rs` 804 行、`agent.rs::forward_subagent` 115 行超過模組上限，不在 module-baseline。

修正：
- `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`：`forward_subagent_text` 開啟時一律安裝 `event_sink`，不再以 `parent_tool_use_id` 為門檻；無 id 時將 `parent_tool_use_id` 輸出為 `null`（REQ-039/071）；把 sink 安裝與 `forward_target` 處理拆為 `install_forward_event_sink` / `forward_subagent_output` 兩個私有函式，使 `forward_subagent` 單一函式降至 100 行內（CI lint 通過）。
- `oh-my-moda/crates/oh-my-moda-cli/src/args.rs`：CLI `forward-subagent` 新增 `--parent-tool-use-id` 選項，作為 CLI 路徑的 `parent_tool_use_id` 來源並傳至 `Agent::forward_subagent()`（生產呼叫點）；壓縮註解使單檔 ≤ 800 行。
- `oh-my-moda/crates/oh-my-moda-agent/tests/forward_subagent_test.rs`：已有 `with_parent_tool_use_id`、`without_parent_tool_use_id`、`text_disabled` 三項測試（端到端驗證）。
- `docs/notes/swe/SA-039.md`：補 `swe-20261659` 筆記（結果／根因／教訓）。

`git log --oneline main..HEAD`：
9737efe26 SA-039: Redo forward_subagent text forwarding with parent_tool_use_id
d83b5c7a9 SA-039: forward_subagent 事件輸出不再以 parent_tool_use_id 為門檻
d7cb74873 SA-039: forward_subagent sink 不再以 parent_tool_use_id 為門檻，並修正 CI lint 違規

驗收條件（REQ-039）：
- AC-039-01：`--print --output-format=stream-json --forward-subagent-text` 時，子代理的 text/thinking 訊息會以 assistant/user 訊息形式出現在輸出中。
- AC-039-02：轉發的訊息包含正確的 `parent_tool_use_id`。
- AC-039-03：未使用 `--forward-subagent-text` 或未使用 `--print --output-format=stream-json` 時，子代理訊息不會被轉發。

本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（0 失敗）。module_lint OK。CI 仍為最終判定。

**已合入：** PR #292 a027d9f44b08129fa68dd40734857deb85a4994c（pr_merge.py）
