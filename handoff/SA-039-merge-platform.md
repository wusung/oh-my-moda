**Task ID:** SA-039
**PR:** #498 https://github.com/wusung/oh-my-moda/pull/498
**分支：** SA-039-swe-20261978
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261978
**Head：** bdb0eceae5a78868b7961ada87ca166d14f87579
**標題：** Redo --forward-subagent-text 端到端生效（內建 agent type＋trait 方法修正）
**開立：** task_pr.py 2026-12-20 14:17:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-039（Redo；本輪：與 main 衝突修正）
**分支：** SA-039-swe-20261978
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261978
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-swe-20261988.md

```
bdb0eceae SA-039: merge main 解衝突（subagent.rs 內建類型改採 D-050 builtin.rs 清單）
85dc017b7 SA-039: Redo --forward-subagent-text 端到端生效（註冊內建 agent type、trait 方法修正、forward-subagent 走 build_model）
```

## 本次修正（推進器退回：PR #498 與 main 衝突，head 85dc017b7）
- `git merge main`（55481a7ae，未 rebase）。唯一衝突：`crates/oh-my-moda-agent/src/subagent.rs::register_builtin_agent_types`。
- 原因：main 已合入 D-050（78cc6d18a），內建 subagent 類型改為 `subagent/builtin.rs` 單一清單（含 `general-purpose`），Agent tool `subagent_type` schema enum 由登記清單產生。
- 處置：採 main 版本，移除本分支在 `subagent.rs` 寫死的類型清單（功能已由 D-050 涵蓋）。本分支其餘修正（`set_forward_subagent_text` 移入 `impl Tool for AgentTool`、事件頂層 `parent_tool_use_id`、`forward-subagent` 走 `build_model`）自動合併無衝突，保留。

## 背景（前一輪）
PM 2026-12-18 判 FAIL：`-p --output-format stream-json --forward-subagent-text` 呼叫 Agent tool 回 `Unknown agent type: general-purpose`、零筆轉發。前一輪根因與修正：
| 退回原因 | 根因 | 修正 |
|---|---|---|
| AC-039-01／04：副代理未執行 | 內建 subagent_type 未註冊 | 本輪改由 main D-050 `builtin.rs` 提供 |
| AC-039-01／03：轉發無生產路徑 | `set_forward_subagent_text` 在 inherent impl，`&mut dyn Tool` 落到 trait 預設 no-op | 移入 `impl Tool for AgentTool` |
| FR-039-02：parent_tool_use_id | 只在 `message` 內 | 事件頂層加 `parent_tool_use_id` |
| AC-039-02：forward_to=file 未落盤 | `forward-subagent` 用 `ModaModel` | 改用 `build_model` |

## 驗收條件與證據（`crates/oh-my-moda-cli/tests/sa039_forward_subagent_text.rs`，CLI 二進位＋mock 端點；合併 main 後重跑）
- `sa039_forwards_subagent_text_with_parent_tool_use_id` ok：子代理 text 以 assistant 事件輸出，頂層 `parent_tool_use_id == "toolu_parent"`（AC-039-01／02）
- `sa039_no_forward_without_flag` ok（AC-039-03）
- `sa039_flag_requires_print_stream_json` ok（AC-039-03）
- `sa039_forward_subagent_command_writes_file` ok（驗收檔 AC-039-02）
- `sa039_forward_subagent_command_stdout` ok（驗收檔 AC-039-01）

## 本機測試（merge 後）
- `cargo check --workspace --tests`：Finished，通過
- `cargo test --workspace --no-fail-fast`：121 組 test result 全數 `0 failed`
- `scripts/py/module_lint.py`：MODULE-LINT OK

## 未做
- 驗收檔 AC-039-03「stderr 擷取」：副代理為行程內物件，無 stderr 管線；現行 REQ-039 已無此條件。
- 主代理一般事件頂層補 `parent_tool_use_id: null`（loop_.rs，stream-json 通用格式項，非本任務範圍）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
