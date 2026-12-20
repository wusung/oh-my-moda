**Task ID:** SA-039
**PR:** #498 https://github.com/wusung/oh-my-moda/pull/498
**分支：** SA-039-swe-20261978
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261978
**Head：** 08dcef80b1df84149a3911af39de3cc05ad7f5cd
**標題：** Redo --forward-subagent-text 端到端生效（內建 agent type＋trait 方法修正）
**開立：** task_pr.py 2026-12-20 14:36:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-039（Redo；本輪：與 main 衝突修正）
**分支：** SA-039-swe-20261978
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261978
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-swe-20261988.md

```
08dcef80b Merge branch 'main' into SA-039-swe-20261978
ddf82689d SA-039: 筆記追記第二次 merge main
c01adc9e8 Merge branch 'main' into SA-039-swe-20261978
0141698d8 Merge branch 'main' into SA-039-swe-20261978
bdb0eceae SA-039: merge main 解衝突（subagent.rs 內建類型改採 D-050 builtin.rs 清單）
85dc017b7 SA-039: Redo --forward-subagent-text 端到端生效（註冊內建 agent type、trait 方法修正、forward-subagent 走 build_model）
```

## 本次修正（推進器退回：PR #498 與 main 衝突）
- 第一次 `git merge main`（55481a7ae，不 rebase）：唯一衝突在 `crates/oh-my-moda-agent/src/subagent.rs::register_builtin_agent_types`。main 的 D-050（78cc6d18a）已把內建 subagent 類型集中到 `subagent/builtin.rs`（含 `general-purpose`），schema enum 也由登記清單產生。採用 main 版本，拿掉本分支自己寫的類型清單。
- 之後 main 陸續合入 SA-096、SA-104、D-060，再 merge 三次都沒有衝突。最新已合到 deab5e571。
- 本分支相對 main 的實際改動（`git diff --stat main...HEAD`）只有 5 個檔：`agent.rs`、`tool/agent.rs`、`commands/forward_subagent.rs`、`tests/sa039_forward_subagent_text.rs`、筆記。

## 前一輪修正（保留）
| 退回原因 | 根因 | 修正 |
|---|---|---|
| AC-039-01／04：副代理未執行 | 內建 subagent_type 未註冊 | 改由 main D-050 `builtin.rs` 提供 |
| AC-039-01／03：轉發無生產路徑 | `set_forward_subagent_text` 在 inherent impl，`&mut dyn Tool` 落到 trait 預設 no-op | 移入 `impl Tool for AgentTool` |
| FR-039-02：parent_tool_use_id | 只在 `message` 內 | 事件頂層加 `parent_tool_use_id` |
| AC-039-02：forward_to=file 未落盤 | `forward-subagent` 用 `ModaModel` | 改用 `build_model` |

## 驗收條件與證據（`crates/oh-my-moda-cli/tests/sa039_forward_subagent_text.rs`，CLI 二進位＋mock 端點；最後一次 merge 後重跑）
- `sa039_forwards_subagent_text_with_parent_tool_use_id` ok：子代理 text 以 assistant 事件輸出，頂層 `parent_tool_use_id == "toolu_parent"`（AC-039-01／02）
- `sa039_no_forward_without_flag` ok（AC-039-03）
- `sa039_flag_requires_print_stream_json` ok（AC-039-03）
- `sa039_forward_subagent_command_writes_file` ok（驗收檔 AC-039-02）
- `sa039_forward_subagent_command_stdout` ok（驗收檔 AC-039-01）

## 本機測試（head 08dcef80b，最後一次 merge 後）
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：124 組 test result 全數 0 failed
- `scripts/py/module_lint.py`：MODULE-LINT OK
- 附註：前幾次全量跑時，PTY 測試 d018_input_echo／sa201_paste_collapse 偶發 10 秒逾時（每次失敗的測試不同）。單獨重跑 sa201 三次、d018 兩次都是 4 passed，與本改動無關。

## 未做
- 驗收檔 AC-039-03「stderr 擷取」：副代理在同一行程內執行，沒有 stderr 可接；現行 REQ-039 已拿掉這條。
- 主代理一般事件頂層補 `parent_tool_use_id: null`（loop_.rs，stream-json 通用格式，不在本任務範圍）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
