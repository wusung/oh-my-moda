**Task ID:** RELEASE-fail-v0.7.0-rc.5
**來源：** 推進器（rel-triage）：CI run 50265162455（release/v0.7.0 @ 5a0a1e139bdd，含 SA-180 backport、SA-049 #317、SA-053 #318、SA-058 #320、SA-073 #323）的 `lint` 與 `build-test` 失敗，由 SA-180 backport 引入。
**退回原因：** SA-180 backport 新增的 mcp_permission.rs 兩個參數級 deny/ask 測試失敗（`test_mcp_parameter_level_deny_blocks_in_bypass_permissions`、`test_mcp_parameter_level_ask_denies_in_non_interactive`），根因為 `permission_gate()` 傳入 `tool_name` 是 `"mcp"` 而非 `mcp__<server>__<tool>`，導致規則不命中、MCP 呼叫被誤放行。

**建議修正點：** 在 backport worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.7.0` 修正 `crates/oh-my-moda-agent/src/loop_/loop_.rs` 的 `permission_gate()`，對 MCP 工具名從 args 提取 `server_name`/`tool_name` 構建 `mcp__<server>__<tool>` 後再進行規則比對（或等價修正），使參數級 deny/ask 規則能正確命中。修正後以 `cargo test -p oh-my-moda-agent mcp_permission` 驗證兩個測試 PASS，再 `bash scripts/backport-register.sh --seal SA-180-backport-v0.7.0` 重新 seal。release.sh 下一輪將合併此分支。

**分類：** 實作缺陷
