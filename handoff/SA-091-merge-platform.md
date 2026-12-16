**Task ID:** SA-091
**PR:** #227 https://github.com/wusung/oh-my-moda/pull/227
**分支：** SA-091-swe-20261516
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-091-swe-20261516
**Head：** 186f8fe830a4435f74e32f0b8741da4698a7a708
**標題：** SA-091 Forward subagent text (stream-json)
**開立：** task_pr.py 2026-12-16 22:20:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-091: 實作 REQ-071 `--forward-subagent-text` 旗標（stream-json）

## 變更
- 新增 `--forward-subagent-text` clap 旗標（`crates/oh-my-moda-cli/src/args.rs`），僅與 `--print` 及 `--output-format=stream-json` 組合合法，否則 exit 2（`main.rs` 驗證）。
- `agent.rs`：新增 `set_forward_subagent_text()`，`forward_subagent()` 第 5 參數 `parent_tool_use_id`。
- `loop_.rs`：`emit_assistant_event()` 帶入 `parent_tool_use_id`；`AgentTool` invoke 前貼上該 ID。
- `tool/agent.rs`：以 `SubagentManager::forward()` 實際分派子代理，開啟時轉發事件並標記 `parent_tool_use_id`。
- `tool/mod.rs`：trait 新增 `set_forward_subagent_text` 預設 no-op。
- `tools.rs`、`device_code_flow.rs`、`agent_prompt.rs`、`forward_subagent.rs`、測試檔：更新建構子呼叫。

## 驗證
- `cargo check --workspace --tests`：清編（僅 warnings）。
- `module_lint.py`：OK（args.rs 壓至 800 行，符合 CI 上限）。
- `cargo test --workspace --no-fail-fast`：全綠，唯一失敗為既有 `commands::import::tests::build_plan_codex_extracts_model_from_toml`（temp dir 路徑不一致，與本改動無關）。

## 附註
- 筆記：`docs/notes/swe/SA-091.md`（段 `## 2026-12-16 swe-20261516`）。
- 未合併，未直接使用 gh，未 prompt platform。
