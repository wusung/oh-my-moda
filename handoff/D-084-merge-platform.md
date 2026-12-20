**Task ID:** D-084
**PR:** #555 https://github.com/wusung/oh-my-moda/pull/555
**分支：** D-084-swe-20262110
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-084-swe-20262110
**Head：** 6771276376da4f590caa05c08d56ca108476361a
**標題：** D-084: --agents 自訂類型委派沿用工具的 subagent_manager
**開立：** task_pr.py 2026-12-21 07:22:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要
D-084：`--agents` 自訂類型經 `Agent` 工具委派時，子代理沿用工具持有的 `subagent_manager`（含自訂類型），不再因找不到自訂名稱而退回 `default` 並印 stderr fallback 警告；自訂 agent 的 `tools` 限制一併生效。

## 變更
- `crates/oh-my-moda-agent/src/tool/agent.rs`：`exec_agent` 建立後賦值 `exec_agent.subagent_manager = self.subagent_manager.clone()`，再呼叫 `set_default_agent_type`。
- `crates/oh-my-moda-agent/tests/subagent_tool_exec_test.rs`：補兩個 stub 測試（子代理 system prompt 含自訂 prompt；`set_default_agent_type` 不落回 default，無 stderr fallback 警告）。

## 驗證
- `cargo check --workspace --tests`：通過（僅既有 warnings）。
- `cargo test --workspace --no-fail-fast`：D-084 相關測試全通過；全工作區僅 `auth::tests` 與 `auth_status` 兩個 target 失敗，均與環境變數 `OMMD_AUTH_TOKEN` 有關，且未碰 auth 程式碼，屬既有環境紅燈，與 D-084 無關。

## 紀錄
commit `677127637` (worktree 分支 D-084-swe-20262110)

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #555 2b829394a6d595c4df866bd8828d57af91e66012（pr_merge.py）
