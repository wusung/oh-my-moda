**Task ID:** D-065
**PR:** #631 https://github.com/wusung/oh-my-moda/pull/631
**分支：** D-065-swe-20262238
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-065-swe-20262238
**Head：** 6826f246d3e7c11fa47a1b0f0a6d23827b5fbc75
**標題：** Redo 呼叫不在清單的工具時回 Claude Code 相同訊息
**開立：** task_pr.py 2026-12-22 23:57:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-065（Redo）
**分支：** D-065-swe-20262238
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-065-swe-20262238
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-065-swe-20262238.md

`git log --oneline main..HEAD`：
```
6826f246d D-065: Redo 呼叫不在清單的工具時回 Claude Code 相同訊息（各權限模式、主代理與子代理）
```

## 對應退回原因
- **#2（實作缺陷）已修正**：`loop_.rs` 找不到工具的共用分支原回 `Tool <名稱> not found`，改為 `No such tool available: <Name>. <Name> is disabled for this session, in subagents as well as here.`（FR-203-07、FR-016-07），`is_error: true` 不變。不特判 PlanMode 工具，主代理與子代理相同。
- **#1b 未做**：`--input-format` 屬 SA-031，PM 判定不計入 D-065。

## 超出 backlog「只改共用分支」的部分
未註冊的工具不再先判定權限（`registered_tool_gate`，`run`／`run_streaming` 共用），`run_streaming` 的 plan mode 短路也略過未註冊工具。理由：讀碼可見 `dontAsk` 預設拒絕、`auto` 走分類器，都會在共用分支之前先回權限訊息；CC 2.1.353 黑箱實測（handoff/D-059-sa-cc-exitplanmode.md）各權限模式都回同一訊息。未註冊的工具沒有可執行的東西，不會因此放行任何動作；已註冊工具的權限判定不變。PreToolUse hook 仍先於此訊息執行，與原行為相同。

## 驗收條件與證據
- 新增 `tests/d065_missing_tool_message.rs`：逐字比對訊息；`run`、`run_streaming` 各跑六種權限模式（ExitPlanMode、EnterPlanMode、bash），子代理跑 bypassPermissions。
- 本機 `cargo check --workspace --tests` rc=0；`cargo test --workspace --no-fail-fast` rc=0：2099 passed、0 failed、1 ignored。module_lint OK。
- 未跑 `tests/acceptance/D-065.sh`：本機不得 build 執行檔，待 rc 部署後由 qa 重驗 #2 與子代理訊息。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #631 cce76bffc98f464a9e008c48cb23f172c4bf0a81（pr_merge.py）
