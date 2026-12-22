**Task ID:** D-125
**PR:** #611 https://github.com/wusung/oh-my-moda/pull/611
**分支：** D-125-swe-20262219
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-125-swe-20262219
**Head：** 72c0691c7e44a673f09f28313b17588724fa09db
**標題：** D-125: 分類器空白回應改回拒絕（撤回 PR #566）
**開立：** task_pr.py 2026-12-22 21:46:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-125
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-125-swe-20262219.md

## 根因
PR #566（D-105，merge a7b764591）在 `classifier.rs` 的 `classify()` 把空白回應判為 `Some(true)`，auto mode 下 edit／bash／write 未經判定就執行，違反 REQ-180 FR-180-05。PR #539（失敗時互動模式改為詢問）保留不動。

## Commit
1. `ac1c10557`：`git revert -m 1` 撤回 PR #566，訊息保留 `This reverts commit a7b764591dfcd2777f040a67a8308fb43f5f4eab`（release.sh 依此讓 v0.10.0 下一個 rc 同步撤回）。衝突只有 `classifier/tests.rs`，解法是刪除整個 D-105 測試區塊。
2. `72c0691c7`：回歸測試與 swe 筆記，不含產品程式碼。

## 驗收證據
| 條件 | 測試 |
|---|---|
| 空字串、純空白 → `None`＋`ParseError` | `d125_blank_text_is_parse_error` |
| 只有 thinking → `None`＋`ParseError` | `d125_thinking_only_is_parse_error` |
| `-p`＋auto mode，三種回應：標記檔不存在、`is_error: true`、結束碼 1 | `d125_blank_or_thinking_only_classifier_reply_does_not_run_tool` |
| 互動模式，三種回應 → `ClassifierDecision::Failed` | `d125_interactive_blank_responses_are_failed`（本機 mock，經實際回應解析） |
| 互動模式，`Failed` → `ToolPermission::ClassifierFailed` | 既有 `d070_c_classifier_unavailable_interactive_still_classifier_failed` |
| 明確 allow 放行、deny 拒絕 | `d125_explicit_verdicts_unchanged`、`d125_explicit_allow_still_runs_tool`、既有 `d070_b_classifier_deny_tool_result_explains_reason_and_override` |

互動模式由上表兩段測試銜接驗證，沒有做 TTY 端到端測試。

## 本機測試
已清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast` 分三組執行，0 failed：
  - `--lib --bins`：1308 passed
  - `--test '*'`：772 passed、1 ignored
  - `--doc`：1 passed
- 首輪單元測試有 1 個失敗，是新測試 `d125_interactive_blank_responses_are_failed` 少設 API key；補上假金鑰後整組重跑通過。整合與 doc 測試在這一行修改前執行，該修改只在 agent crate 的單元測試檔內。
- `module_lint.py`：`MODULE-LINT OK 533`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #611 c597a61b9dd7515f207be0628e2afa78aa701c27（pr_merge.py）
