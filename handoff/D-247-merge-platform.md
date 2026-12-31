**Task ID:** D-247

**暫緩合併：** lead 的放行測試（含 d247_ 互動測試）還沒跑完；通過並更新 PR 說明後由 lead 刪除此行。
**PR:** #1107 https://github.com/wusung/oh-my-moda/pull/1107
**分支：** D-247-swe-20262786
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-20262786
**Head：** b5b095028d1518e064c5a4d57639e47343438161
**標題：** D-247: 互動模式中 hook 警告不得疊在串流回覆上
**開立：** task_pr.py 2026-12-31 21:55:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-247：互動模式中 hook 警告不得疊在串流回覆上

## 摘要
把 oh-my-moda-agent / oh-my-moda-hooks 內非測試的 `eprintln!`（互動會話期間可能印出者）全部改為 `oh_my_moda_config::terminal_output::print(|| eprintln!(…))`。`print` 會先收起畫面上未確定的回覆（含進度列），再印出，然後重畫，所以 hook 警告不再疊在即時回覆上；`-p`、啟動前、逐行輸出沒有底部區時等同直接 `eprintln!`，stderr 內容不變。

## Task ID
D-247

## 分支
D-247-swe-20262786

## worktree
/home/ubuntu/Workspace/oh-my-moda-wt/D-247-swe-20262786/oh-my-moda

## 交接單
/home/ubuntu/Workspace/oh-my-moda/handoff/D-247-swe-20262786.md

## git log --oneline main..HEAD
b5b095028 Merge branch 'main' into D-247-swe-20262786
dcbd26809 D-247: 印出警告前先清掉工具的進度列
e4411cc9f D-247: 測試先等警告出現再等回合完成，避免時序失敗
1a0c2ef2d D-247: 將互動會話期間的 hook 警告改為 terminal_output::print（Commit 2）
7696a6787 D-247: 修正測試，警告在回覆串流中出現
d638ba581 D-247: 先加 hook 警告不得疊在串流回覆上的測試（Commit 1）

## 改了哪些檔與原因
- oh-my-moda-agent/src/*.rs（agent.rs、agent/history_injection.rs、compact/mod.rs、history.rs、loop_/debug_tools.rs、loop_/generate.rs、loop_/loop_guard.rs、loop_/max_turns.rs、loop_/mention_files.rs、loop_/offers.rs、loop_/permission_request.rs、loop_/post_tool_hook.rs、loop_/pre_compact_hook.rs、loop_/pre_tool_hook.rs、loop_/preserved.rs、loop_/prompt_answer.rs、loop_/skill_shell.rs、loop_/stop_hook.rs、loop_/terminal_prompt.rs、slash_commands.rs、subagent/mcp_run.rs、subagent/tool_filter.rs、tool/agent/child_model.rs、tool/bash.rs、tool/memory.rs、tool/sandbox/registry.rs、tool/skill/binding.rs、tool/subagent.rs）：互動會話期間可能印出的 eprintln! 改為 terminal_output::print。例外維持原樣：tool/sandbox/net/launcher.rs（獨立行程）；agent.rs 兩處 ommd: scratchpad: 與 falling back to 'default'、scratchpad.rs、run_budget.rs、plugin/loading.rs、subagent/definitions/mod.rs、loop_/max_turns.rs 的 OMMD_MAX_ITERATIONS（啟動時或只在 -p 印出，無進度列）。
- oh-my-moda-cli/src/bottom_bar/live.rs、oh-my-moda-ui/src/progress_line.rs、oh-my-moda-ui/src/progress_line/tests.rs：print 時先清掉進度列，印出期間不讓進度列重畫。
- oh-my-moda-hooks/src/hook.rs（skipping empty hook command）、src/hook/stop.rs、src/http/headers.rs warn_once：子代理的 hook 警告由此印出，也改用 terminal_output::print。
- docs/notes/swe/D-247.md：做法、例外與理由、測試結果。
- crates/oh-my-moda-cli/tests/it/d247_warning_above_reply.rs（新增）+ tests/it/main.rs 登記：PTY 測試，驗證警告自成一列、只出現一次、不跟進度列、分隔線 2 條、模式列 1 列、草稿仍在輸入列；-p 測試驗證警告在 stderr 恰好一次、stdout 不含。

## 驗收條件
- 串流中由背景子代理觸發一次 hook 警告：警告完整出現一次，回覆文字、底部區與輸入草稿都不受影響。
- `-p` 時：警告仍在 stderr、不進 stdout。
- `quick_test.py check` 三個 crate（oh-my-moda-hooks、oh-my-moda-agent、oh-my-moda-cli）QUICK PASS；`module_lint.py` OK，baseline 未調高。
- 互動測試改動前失敗、改動後通過；`-p` 測試改動前後皆通過。

TASKPR OPEN
