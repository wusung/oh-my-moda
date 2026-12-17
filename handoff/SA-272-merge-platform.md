**Task ID:** SA-272
**PR:** #299 https://github.com/wusung/oh-my-moda/pull/299
**分支：** SA-272-swe-20261665
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-272-swe-20261665
**Head：** 93fe235aecf7569e86f8df0d898962e4f76d3837
**標題：** SA-272: MCP 工具參數級 deny/ask 規則
**開立：** task_pr.py 2026-12-18 04:03:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-272：MCP 工具參數級 deny/ask 規則

### 變更摘要
依 REQ-266 實作 ommd 權限規則系統對單一 MCP 工具參數的 deny 與 ask 規則，支援格式 `mcp__<server>__<tool>(<param>:<pattern>)`（例如 `mcp__github__create_pull_request(repo:acme*)`），達成 AC-266-01／AC-266-02。

### 檔案變更
- `crates/oh-my-moda-config/src/permission_rules.rs`：新增 `mcp_full_tool_name`、`mcp_call_info`、`mcp_rule_matches`、`first_matching_mcp_rule`、`evaluate_mcp_rules`、`evaluate_mcp_for_tool_args`，支援參數級規則比對；deny > ask > allow 優先序不變；不影響現有整層 MCP 工具層級規則（NFR-266-01）。
- `crates/oh-my-moda-agent/src/loop_.rs`：`permission_gate` 中 mcp `call_tool` 呼叫改用參數級規則評估；非 mcp 或非 call_tool 走一般路徑。
- `crates/oh-my-moda-config/src/permission_rules/tests.rs`：新增 8 個 MCP 參數級規則單元測試。
- `crates/oh-my-moda-agent/src/loop_/mcp_permission.rs`：新增 4 個整合測試（deny 阻擋、BypassPermissions 下 deny 仍生效、參數不符放行、ask 非互動預設拒絕、非 call_tool 不攔截）。

### 驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：全綠（d018_input_echo、sa201_paste_collapse 為預先存在的 PTY/終端環境失敗，與本更改無關）
- `module_lint.py --report`：MODULE-LINT OK（permission_rules.rs 798 ≤ 800；loop_.rs 1368 = baseline；loop_/tests.rs 973 = baseline；mcp_permission.rs 225 ≤ 800）

### 相關需求
REQ-266（MCP 工具參數級 deny/ask 規則），依賴 REQ-005（MCP）、REQ-153（權限規則）。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #299 35c1d4ef015f0800248b97309f1641f8bbeadc7d（pr_merge.py）
