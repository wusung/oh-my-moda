**Task ID:** D-084
**PR:** #860 https://github.com/wusung/oh-my-moda/pull/860
**分支：** D-084-swe-20262487
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-084-swe-20262487
**Head：** 23648834352bd4973aa5ecee10f8b4945ce1acae
**標題：** Redo --agents 定義的 model 下放給子代理（FR-035-04／AC-035-17）
**開立：** task_pr.py 2026-12-26 21:53:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-084
分支: D-084-swe-20262487
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-084-swe-20262487
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-swe-20262487.md

git log --oneline main..HEAD:
236488343 D-084: Redo --agents 定義的 model 下放給子代理（FR-035-04／AC-035-17）

## 退回原因與逐條修正

退回檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-084.md（PM 重驗 2026-12-25，FAIL #4）

#4（FR-035-04、AC-035-17）：子代理未使用 `--agents` 定義的 `model`（請求 model 為主會話模型 `moda-d084`，預期 `moda-d084-m`）。PM 判定併入 D-084 Redo，不另登錄；同一條執行路徑（tool/agent.rs 的 exec_agent），與條件 2（tools 限制）同一條 AC 族。

修正：
- `crates/oh-my-moda-agent/src/subagent.rs`：`AgentType` 新增 `model: Option<String>`（`#[serde(default)]`），`--agents` 定義的 `model` 被載入。
- `crates/oh-my-moda-agent/src/tool/agent.rs`：`invoke()` 以新輔助函式 `subagent_model()` 解析子代理模型；類型定義有 `model` 時使用之（仍須通過 availableModels/deniedModels，REQ-175 FR-175-11；不套用 validate_args 的 sonnet/opus/haiku/fable 白名單），未設定時沿用父模型（D-037）。`invoke()` 維持 ≤100 行，未新增 module-lint 違規。
- `crates/oh-my-moda-agent/src/subagent/builtin.rs`：內建類型 `model: None`（行為不變，沿用父模型）。
- `crates/oh-my-moda-agent/src/subagent/tool_filter/tests.rs`、`crates/oh-my-moda-cli/tests/agent_prompt.rs`、`crates/oh-my-moda-cli/src/commands/agent_prompt/tests.rs`：結構體初始化補 `model: None`。
- `crates/oh-my-moda-cli/tests/d084_subagent_tools.rs`：`delegate` 新增 `model` 參數；新增 stub 測試 `custom_type_uses_defined_model_for_child`（子代理請求 model=moda-d084-m）與 `custom_type_without_model_keeps_parent_model`。
- `docs/notes/swe/D-084.md`：尾端追加 `## 2026-12-26 swe-20262487 Redo` 節（結果／根因／教訓，事實式）。

## 驗收條件（來自 docs/acceptance/D-084.md 重驗段，與 PM Redo 範圍 1～4）

- 條件 1：子代理使用自訂 prompt，stderr 沒有 fallback 警告。（PASS：1a、1b）
- 條件 2：自訂 agent 的 `tools` 限制一併生效。（PASS：2a、2b）
- Redo 3：ommd 與 CC 工具名都接受（PASS：3a、3c）；內建 explorer 限制生效（PASS：3b）；未設定 tools 提供全部工具（PASS：3d）。
- Redo 4（FR-035-04、AC-035-17）：子代理使用定義的 `model` `moda-d084-m`。（PASS：4，本次修正）
- AC-035-17：主會話後續請求的 `tools` 不變。（PASS：5）
- stub 測試：涵蓋自訂類型、內建 explorer、未設定 tools。（PASS：d084_subagent_tools 11/11）

不在本項：`disallowedTools` 與 CC record 格式（屬 SA-035）；REQ-153 FR-153-26 與 D-084 無關（PM 已確認不納入）。

## 本地驗證

- `cargo check --workspace --tests`：通過。
- `scripts/py/module_lint.py`：OK，未新增違規。
- `cargo test --workspace --no-fail-fast`：`d084_subagent_tools` 11/11 通過；其餘 5 個 target 失敗（d089_thinking、d235_worktree_state、sa355_approval_menu、d106_default_retry、d115_redirect_key_guard）與 D-084 改動檔集無交集，屬預先存在環境問題，不回歸。

不合併、不移除 worktree、不直接執行 gh；推進器之後開 review tab 與合併。

**已合入：** PR #860 11d025f7d819e08537a690ac82fa3dea49dfb7a3（pr_merge.py）
