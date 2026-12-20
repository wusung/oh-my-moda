**Task ID:** SA-039
**PR:** #498 https://github.com/wusung/oh-my-moda/pull/498
**分支：** SA-039-swe-20261978
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261978
**Head：** 85dc017b70904e21d626d8e4ef9d8e666307d0dd
**標題：** Redo --forward-subagent-text 端到端生效（內建 agent type＋trait 方法修正）
**開立：** task_pr.py 2026-12-20 13:26:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-039（Redo）
**分支：** SA-039-swe-20261978
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261978
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-swe-20261978.md

```
85dc017b7 SA-039: Redo --forward-subagent-text 端到端生效（註冊內建 agent type、trait 方法修正、forward-subagent 走 build_model）
```

## 背景
PM 2026-12-18 判 FAIL 沿用 2026-12-04 @a153fcc 的驗收證據（PR #292 合入前）。本輪以 CLI＋mock Messages API 端到端實測 main（db09fc63a），確認仍不生效：`-p --output-format stream-json --forward-subagent-text` 呼叫 Agent tool 回 `{"error":"Unknown agent type: general-purpose"}`，零筆轉發訊息。

## 逐條對應退回原因的修正
| 退回原因 | 根因 | 修正 |
|---|---|---|
| AC-039-01／04：副代理未執行、輸出未轉發 | `SubagentManager` 只註冊 `default`；Agent tool schema enum 的 subagent_type（general-purpose、explore、plan…）全未註冊 | `subagent.rs` 註冊 Claude Code 內建類型 |
| AC-039-01／03：轉發機制無生產路徑生效 | `AgentTool::set_forward_subagent_text` 寫在 inherent impl；CLI 經 `&mut dyn Tool` 呼叫落到 trait 預設 no-op（實測 invoke 時 fwd=false） | 移入 `impl Tool for AgentTool` |
| REQ-039 FR-039-02：parent_tool_use_id | 只寫在 `message` 內 | 事件頂層加 `parent_tool_use_id`（對標 Claude Code SDK 訊息），保留 message 內欄位 |
| AC-039-02：forward_to=file 未落盤 | `forward-subagent` 子命令用 `ModaModel`（/chat/completions），與 `-p` 主路徑 `build_model` 不一致 | 改用 `build_model`；移除除錯 eprintln |

## 驗收條件與證據（新增 `crates/oh-my-moda-cli/tests/sa039_forward_subagent_text.rs`，CLI 二進位＋mock 端點）
- `sa039_forwards_subagent_text_with_parent_tool_use_id`：子代理 text 以 assistant 事件輸出，頂層 `parent_tool_use_id == "toolu_parent"`；主代理訊息為 null（REQ AC-039-01／02）
- `sa039_no_forward_without_flag`：未加旗標不轉發（REQ AC-039-03）
- `sa039_flag_requires_print_stream_json`：非 stream-json 拒絕（REQ AC-039-03）
- `sa039_forward_subagent_command_writes_file`：`ommd forward-subagent --metadata '{"forward_to":"file",...}'` 子代理執行、檔案內容＝子代理輸出（驗收檔 AC-039-02）
- `sa039_forward_subagent_command_stdout`：forward_to=stdout 輸出到 stdout（驗收檔 AC-039-01）
- 修正前在 main 跑同一測試：forwards 測試 FAIL（Unknown agent type／零轉發），修正後 5 passed

## 本機測試
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：116 組，唯一失敗 `commands::plugin::install::tests::install_command_exit_zero_no_stderr_both_false`（與本改動無關的檔案；單獨重跑 3 次皆 `test result: ok. 1 passed`，並行負載下 flaky）
- `module_lint.py`：MODULE-LINT OK（agent.rs 800 行）

## 未做
- 驗收檔 AC-039-03「stderr 擷取」：副代理為行程內物件，無 stderr 管線；現行 REQ-039 已無此條件。
- 主代理一般事件頂層補 `parent_tool_use_id: null`（loop_.rs，屬 stream-json 格式通用項，非本任務範圍）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
