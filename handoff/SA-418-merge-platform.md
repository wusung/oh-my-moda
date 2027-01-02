**Task ID:** SA-418
**PR:** #1227 https://github.com/wusung/oh-my-moda/pull/1227
**分支：** SA-418-swe-20263022
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-418-swe-20263022
**Head：** a51c7df8e285b91881dc84abebedfb4a3426cee1
**標題：** SA-418: 子代理最終回報掃描與 Subagent hand-back 框架
**開立：** task_pr.py 2027-01-02 04:51:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-418（REQ-404）
**分支:** SA-418-swe-20263022
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-418-swe-20263022/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-418-swe-20263022.md

`git log --oneline main..HEAD`：
```
a51c7df8e2 SA-418: commit 3 框架接線、代號順序與整合測試
8c5c8df44c SA-418: commit 2 接線掃描模組至 Agent 工具結果與 PostToolUse hook
7737c501d5 SA-418: commit 2 調整掃描代號順序與對應測試
8c70e627a2 SA-418: 新增子代理回報掃描模組與單元測試（commit 1）
```

改了哪些檔與原因（僅 SA-418 相關，以 crates/ 為主）：
- `crates/oh-my-moda-agent/src/subagent/output_scan.rs`（新 commit 1，commit 3 改 CODE_ORDER 與新增 `frame()`）：純函式掃描 `scan(&str) -> Scanned{text, codes}`、`note()`；中和指令形標籤、偽造前綴、`Human:`/`Assistant:`；權限字樣僅標記代號；代號依 CC 2.1.358 實測順序去重；新增 `frame()` 產出 `[Subagent hand-back]` 前景框架（每行縮排兩格，末行 `agentId:`）。
- `crates/oh-my-moda-agent/src/subagent.rs`（commit 1）：依字母序註冊 `pub(crate) mod output_scan;`。
- `crates/oh-my-moda-agent/src/tool/agent.rs`（commit 2）：`run_subagent` 回傳的 `"output"` 放掃描後文字，命中加 `"harness_note"`；`subagent_id` 在結果中。
- `crates/oh-my-moda-agent/src/loop_/post_tool_hook/response.rs`（commit 2, 3）：`agent()` 直接讀 `result["harness_note"]`，有 note 時 hook 看到兩個 text 區塊（標記行 + output）；不對已中和的 `output` 重新掃描（Lead 審查 ac45256308 修正）。
- `crates/oh-my-moda-agent/src/loop_/post_tool_hook/response/tests.rs`（commit 3）：新增 `sa418_agent_hook_hit_two_text_blocks`、`sa418_agent_hook_no_hit_one_text_block`。
- `crates/oh-my-moda-agent/src/loop_/skill_call.rs`（commit 3）：`tool_result_text` 對 `Agent` 工具返回加框架的純文字，供模型訊息與會話紀錄。
- `crates/oh-my-moda-agent/src/loop_/tool_call.rs`（commit 3）：`exec_single_tool` 畫面顯示用原 JSON，模型與紀錄用加框架純文字。
- `crates/oh-my-moda-cli/tests/it/sa418_subagent_output_scan.rs`（新 commit 3）：整合測試，含標籤與純文字兩種情況。
- `crates/oh-my-moda-cli/tests/it/main.rs`（commit 3）：依字母序登記 `sa418_subagent_output_scan`。
- `docs/usage.md`（commit 3）：新增「子代理最終回報掃描與框架（SA-418，REQ-404）」章節。

驗收條件：
- `module_lint`：MODULE-LINT OK 1689
- 本地 `cargo test -p oh-my-moda-agent --lib sa418_`：21 passed，0 failed；`sa346_`：12 passed，0 failed
- `quick_test sa418_`（agent --lib）：QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53197193193，21 passed，0 failed
- `quick_test sa418_`（cli --test it）：QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53197491341，2 passed，0 failed
- 未合併、未移除 worktree（開 task PR 僅）

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #1227 e66de8cde00a96208bc8bbbe8df55c73ab4de91a（pr_merge.py）
