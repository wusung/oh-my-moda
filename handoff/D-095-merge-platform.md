**Task ID:** D-095
**PR:** #560 https://github.com/wusung/oh-my-moda/pull/560
**分支：** D-095-swe-20262123
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-095-swe-20262123
**Head：** 7da0dbd068eabcbf3de2b88f849d3d54dc25579c
**標題：** D-095: Manual 模式免權限工具不再逐次詢問
**開立：** task_pr.py 2026-12-21 08:11:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

D-095（defect，Medium，v0.10.0）：Manual 模式下不需權限的工具（todowrite 等）仍逐次詢問「Manual mode: per-call approval required」，與 Claude Code 的 TodoWrite 不一致（SA-251 驗收疑點）。

## 改動

- `crates/oh-my-moda-agent/src/tool/mod.rs`：`Tool` trait 新增 `fn requires_permission(&self) -> bool`，預設 `true`（fail-safe）。
- 依 CC 工具表將免權限工具標為 `false`：read、glob、grep、todowrite、Agent 與 subagent 家族（create_subagent/get_subagent/list_subagents/terminate_subagent）、sendmessage、enter_plan_mode。
- bash、write、edit、fs、webfetch、memory、mcp、enter_worktree、exit_worktree、exit_plan_mode 維持預設 `true`。
- `crates/oh-my-moda-config/src/permission.rs`：`classify_tool` 新增 `requires_permission: bool` 參數；`false` → `ToolClass::ReadOnly`（Manual 模式不逐次詢問），否則既有名稱／引數邏輯；permissions.deny／ask 規則由 `decide()` 優先評估（deny 一律擋，不受屬性影響）；ExitPlanMode 維持現行 plan 審批流程。
- `crates/oh-my-moda-agent/src/loop_.rs`：`permission_gate` 從已登記的 `self.tools` 讀取 `requires_permission`（未登記工具預設 true）。
- 測試：`permission/tests.rs` 新增 `classify_tool_mapping` 免權限案例、`decide_manual_exempt_tool_not_prompted`、`decide_deny_still_blocks_exempt_tool`；更新既有呼叫。

## 驗證

- `cargo check --workspace --tests`：通過（worktree 例外允許）
- `cargo test --workspace --no-fail-fast`：全通過，唯 8 個測試因殼層環境變數（ANTHROPIC_AUTH_TOKEN 等；需本機模型 stub）失敗，以 `env -u` 乾淨環境重跑皆 PASS，與本改動無關。

## 驗收條件（D-095 backlog）

- Manual 模式：todowrite 等免權限工具決策為 Allow（不逐次詢問）；bash 等需權限工具仍 Prompt。
- deny 規則命中免權限工具仍為 Deny。
- commit 含 Task ID；開 task PR（本單）。

Co-Authored-By: Claude Code <noreply@anthropic.com>
