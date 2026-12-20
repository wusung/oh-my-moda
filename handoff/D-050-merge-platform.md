**Task ID:** D-050
**PR:** #494 https://github.com/wusung/oh-my-moda/pull/494
**分支：** D-050-swe-20261964
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-050-swe-20261964
**Head：** 78cc6d18a5893ce9d7c2c0ec7aa1a1d036efefc0
**標題：** D-050: Agent 工具 subagent_type 由實際登記清單產生、補 general-purpose
**開立：** task_pr.py 2026-12-20 12:25:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-050：Agent 工具 subagent_type 由實際登記清單產生、補 general-purpose

### 裁決對照
1. **補 general-purpose、未指定時預設**：`crates/oh-my-moda-agent/src/subagent/builtin.rs:11`（`DEFAULT_SUBAGENT_TYPE`）、`:32`（登記）；`crates/oh-my-moda-agent/src/tool/agent.rs:238`（`unwrap_or(DEFAULT_SUBAGENT_TYPE)`）。測試 `missing_subagent_type_defaults_to_general_purpose`。
2. **enum 與檢查同一來源（含自訂 agents）**：`crates/oh-my-moda-agent/src/subagent.rs:347` `agent_type_names()`；`tool/agent.rs:128`（schema enum）、`tool/agent.rs:~167`（validate_args 用 `get_agent_type`）。刪除兩處寫死陣列。內建清單唯一來源 `subagent/builtin.rs:26` `builtin_agent_types()`，由 `subagent.rs:136` 登記；原 `Agent::register_builtin_agent_types`（agent.rs）已移除（agent.rs 800→751 行）。測試 `every_schema_enum_value_creates_subagent`、`custom_agent_type_appears_in_schema_and_creates`。
3. **只列有實作的類型**：見下方移除／保留清單。
4. **未知類型明確錯誤並列出可用類型**：`subagent.rs:358` `unknown_agent_type_error()`，用於 `create_subagent`（`:184`）與 `forward`（`:417`）；工具檢查錯誤 `Invalid subagent_type: X. Expected one of [...]`。測試 `unknown_subagent_type_lists_available_types`。
5. **未沿用 D-050-swe-ommd**：本 worktree 自 main 50025e6b1 重新實作。

### 類型清單
- 移除（schema 中無實作）：`fork`、`claude`、`explore`、`statusline-setup`
- 保留／列出（皆已登記，可建立）：`claude-code-guide`、`code-review`、`default`、`explorer`、`general-purpose`（新增）、`plan`，以及 `--agents` 載入的使用者自訂類型

### 測試
- 新增 `crates/oh-my-moda-agent/tests/d050_subagent_types.rs`（4 項：(a)(b)(c)(d)）；subagent model 用行程內 stub，settings 端點指向 127.0.0.1 stub＋隨機 key（斷言 0 次連線），HOME／cwd 為暫存目錄。
- (a) 在舊碼 50025e6b1 FAIL：`fork 建立失敗：Unknown agent type: fork`。
- 更新 `tests/tool/agent_validation_test.rs` 兩處斷言（錯誤訊息改列登記清單；`fork` → `general-purpose`）。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：passed 1549、failed 3（`d018_input_echo` 2 項 pty、`plugin::install::install_command_exit_zero_no_stderr_both_false` 1 項），三者單獨重跑皆通過（平行干擾）。
- `module_lint.py`：MODULE-LINT OK 401。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #494 cc650a95f4beaacd51b7e65fb7a793299fb00143（pr_merge.py）
