**Task ID:** RELEASE-fail-v0.7.0-rc.5（SA-180 backport 修正）
**From:** rel-triage（出版專用臨時 tab，已停用，由本會話處理）
**To:** swe（回退檔：SA-180-backport-v0.7.0 worktree）
**Background:** RELEASE-fail v0.7.0-rc.5，CI run 50265162455（release/v0.7.0 @ 5a0a1e139bdd）的 `lint` 與 `build-test` 失敗，由 SA-180 backport 引入。rel-swe 名額已關（REL_OFF），改用一般 swe 名額派工。
**分支／worktree：** 沿用現有 backport 分支 `SA-180-backport-v0.7.0`（head `198167e5f`，已 seal，需修正後重新 seal），worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.7.0`，不另開分支，不合併 main。
**Root cause：** `crates/oh-my-moda-agent/src/loop_/mcp_permission.rs`（SA-180 新增檔）的兩個參數級 deny/ask 測試失敗：
- `test_mcp_parameter_level_deny_blocks_in_bypass_permissions` (line 114)
- `test_mcp_parameter_level_ask_denies_in_non_interactive` (line 178)
`permission_gate()`（loop_.rs:394）傳入 `evaluate_rules()` 的 `tool_name` 是 `"mcp"`（HashMap 工具 key），而非 `mcp__github__create_pull_request`，導致規則不命中、MCP 呼叫被誤放行。
**Steps:**
1. Read AGENTS.md，回覆 hash 與行數。
2. Read verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.7.0-rc.5-verify-fail.md`，找出失敗項目與建議修正點。
3. 在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.7.0/oh-my-moda/crates/oh-my-moda-agent/src/loop_/loop_.rs` 修正 `permission_gate()`，對 MCP 工具名從 args 提取 `server_name`/`tool_name` 構建 `mcp__<server>__<tool>` 後再進行規則比對（或等價修正），使參數級 deny/ask 規則能正確命中。只修本任務的問題。
4. 在 worktree 內 `cargo test -p oh-my-moda-agent mcp_permission` 驗證兩個測試 PASS；再 `cargo check --workspace --tests` 確認無編譯錯誤。
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.7.0 commit -m "RELEASE-fail v0.7.0-rc.5: 修正 SA-180 backport MCP 參數級 deny/ask 規則比對" -- <修正的檔案…>`。
6. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal SA-180-backport-v0.7.0` 重新 seal。
7. 完成後回覆 rel-triage，附 commit hash 與 seal 結果。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow，流程規則正本：reference/lifecycle.md §1、reference/handoff.md §4.1）；triage 不自己改程式碼，此單由 swe 執行。
