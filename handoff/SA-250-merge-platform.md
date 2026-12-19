**Task ID:** SA-250
**PR:** #267 https://github.com/wusung/oh-my-moda/pull/267
**分支：** SA-250-swe-20261587
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-swe-20261587
**Head：** 990e1477b98abb3a36cf953c09d5e7d9d6f552ca
**標題：** Redo agent-prompt --json 列出子代理 system prompt（含「子代理」標示）
**開立：** task_pr.py 2026-12-17 11:57:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-250（Redo：驗收失敗退回）
**分支：** SA-250-swe-20261587
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-250-swe-20261587
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-250-swe-20261587.md

## 修正說明
AC-239-02：`ommd agent-prompt --json </dev/null` 因 `--json` 非定義旗標且 `agent`/`prompt` 為必填位置參數，clap 直接拒絕並退出，未輸出任何代理類型提示詞，grep "子代理" 失敗（見 docs/acceptance/SA-250.md AC-239-02 ❌）。五種代理類型的 `prompt` 欄位已含「你是子代理（subagent）」（agent.rs register_builtin_agent_types），缺失在於 `--json` 列出機制不存在。

## 修改內容
1. `oh-my-moda/crates/oh-my-moda-cli/src/commands/args/agent_prompt.rs`：新增 `--json` 旗標；`agent`/`prompt` 改為 `required_unless_present = "json"`。
2. `oh-my-moda/crates/oh-my-moda-cli/src/commands/agent_prompt.rs`：`run()` 在 `--json` 時列出所有已註冊代理類型並序列化為 JSON（含 `prompt` 欄位），再早於 model 呼叫返回；新增 `run_agent_prompt_json()` 輔助函數，將 `run` 壓至 100 行以內（module_lint）。
3. `docs/notes/swe/SA-250.md`：補記 2026-12-17 swe-20261587 Redo 筆記。

## 驗收條件（REQ-239 / AC-239）
- AC-239-02：`ommd agent-prompt --json` 輸出的各代理類型 `prompt` 欄位含「子代理」字樣 → 符合 FR-239-02。
- AC-239-01／AC-239-03：⏭（模型端點 127.0.0.1:4000 回 HTTP 402，非實作缺陷，未動）。

## 本地驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：全綠
- `scripts/py/module_lint.py`：MODULE-LINT OK

**git log --oneline main..HEAD：**
990e1477 SA-250: Redo 修正 ommd agent-prompt --json 列出所有代理類型並顯示 system prompt（含「子代理」標示，滿足 REQ-239 FR-239-02 / AC-239-02）

**已合入：** PR #267 5ee2d24b5f8d9fbdd76b5540500767422ca3c293（pr_merge.py）
