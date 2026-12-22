**Task ID:** SA-039
**PR:** #498 https://github.com/wusung/oh-my-moda/pull/498
**分支：** SA-039-swe-20261978
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261978
**Head：** a52e72b6210e9df455988f5890f6872dacd4e9a4
**標題：** Redo --forward-subagent-text 端到端生效（內建 agent type＋trait 方法修正）
**開立：** task_pr.py 2026-12-20 15:55:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-039（Redo；本輪：與 main 衝突修正）
**分支：** SA-039-swe-20261978
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-20261978
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-039-swe-20262004.md

```
a52e72b62 Merge branch 'main' into SA-039-swe-20261978
c2b2368a6 SA-039: merge main 解衝突（forward_subagent 保留 build_model；sa039 測試依 D-064 補設 OMMD_MODEL）
08dcef80b Merge branch 'main' into SA-039-swe-20261978
ddf82689d SA-039: 筆記追記第二次 merge main
c01adc9e8 Merge branch 'main' into SA-039-swe-20261978
0141698d8 Merge branch 'main' into SA-039-swe-20261978
bdb0eceae SA-039: merge main 解衝突（subagent.rs 內建類型改採 D-050 builtin.rs 清單）
85dc017b7 SA-039: Redo --forward-subagent-text 端到端生效（註冊內建 agent type、trait 方法修正、forward-subagent 走 build_model）
```

## 本次修正（推進器退回：PR #498 與 main 衝突，head 08dcef80b）
- `git merge main`（c2b2368a6，不 rebase）：唯一衝突在 `commands/forward_subagent.rs` 的 model 建立行。main 的 D-064（452c795f8）把 `ModaModel::new(...)` 改為 `.with_default_model(settings.resolved_model())`；本分支已改用 `build_model`（與 `-p` 主路徑相同）。採本分支版本。`build_model` 經 `settings.model_name()` → `resolved_model()`，已套用 D-064 語意。
- D-064 拿掉隱含預設模型後，本分支新增的 `tests/sa039_forward_subagent_text.rs` 有 2 個測試 exit 1（`no model configured`）。比照 D-064 對其他整合測試的處理，在 `base_command` 補 `.env("OMMD_MODEL", "moda")`，只改測試。
- 再 merge 最新 main（a52e72b62，含 3722cc99c），沒有衝突。
- 本分支相對 main 的實際改動（`git diff --stat main...HEAD`）：5 個檔，351 行新增、16 行刪除。

## 前一輪修正（保留）
| 退回原因 | 根因 | 修正 |
|---|---|---|
| AC-039-01／04：副代理未執行 | 內建 subagent_type 未註冊 | 改由 main D-050 `builtin.rs` 提供 |
| AC-039-01／03：轉發無生產路徑 | `set_forward_subagent_text` 在 inherent impl，`&mut dyn Tool` 落到 trait 預設 no-op | 移入 `impl Tool for AgentTool` |
| FR-039-02：parent_tool_use_id | 只在 `message` 內 | 事件頂層加 `parent_tool_use_id` |
| AC-039-02：forward_to=file 未落盤 | `forward-subagent` 用 `ModaModel` | 改用 `build_model` |

## 驗收條件與證據（`crates/oh-my-moda-cli/tests/sa039_forward_subagent_text.rs`，CLI 二進位＋mock 端點；head a52e72b62，5 passed）
- `sa039_forwards_subagent_text_with_parent_tool_use_id` ok：子代理 text 以 assistant 事件輸出，頂層 `parent_tool_use_id == "toolu_parent"`（AC-039-01／02）
- `sa039_no_forward_without_flag` ok（AC-039-03）
- `sa039_flag_requires_print_stream_json` ok（AC-039-03）
- `sa039_forward_subagent_command_writes_file` ok（驗收檔 AC-039-02）
- `sa039_forward_subagent_command_stdout` ok（驗收檔 AC-039-01）

## 本機測試（head a52e72b62）
- `cargo check --workspace --tests`：通過
- `scripts/py/module_lint.py`：MODULE-LINT OK 437
- `cargo test --workspace --no-fail-fast`：128 組 test result，其中 7 組有失敗，共 16 個測試：
  - 14 個與 main CI run 50597462531（MAIN-CI-fail-b3edeebdc874）失敗清單相同：d060_max_tokens 5、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1。原因都是 `no model configured`，是 D-064 的 main 既有問題，triage 已另派 D-060 Redo 與 MAIN-CI-fail verify-fail 單修，不在本任務範圍。
  - 2 個 d018_input_echo PTY 測試在並行時 10 秒逾時；單獨重跑為 4 passed。

## 未做
- 上述 14 個 main 既有失敗：屬 MAIN-CI-fail-b3edeebdc874／D-060，不屬本任務。
- 驗收檔 AC-039-03「stderr 擷取」：副代理在同一行程內執行，沒有 stderr 可接；現行 REQ-039 已拿掉這條。
- 主代理一般事件頂層補 `parent_tool_use_id: null`（loop_.rs，stream-json 通用格式，不在本任務範圍）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #498 385063ba2378e664183825d8d9c3f09d056805b1（pr_merge.py）
