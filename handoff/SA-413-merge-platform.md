**Task ID:** SA-413
**PR:** #1248 https://github.com/wusung/oh-my-moda/pull/1248
**分支：** SA-413-swe-20263129
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-413-swe-20263129
**Head：** 8e91bc61e14e8c43fb4e98a61b45666a017b48a3
**標題：** SA-413: REQ-309 第二批 hook 事件；拆小 run/process_tool_call 符合 module_lint
**開立：** task_pr.py 2027-01-02 19:21:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-413 / swe-20263129
分支: SA-413-swe-20263129
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-413-swe-20263129
派工單: /home/ubuntu/Workspace/oh-my-moda-wt/SA-413-swe-20263129/handoff/SA-413-swe-20263129.md

git log --oneline main..HEAD:
8e91bc61e1 SA-413: 將 run/process_tool_call 拆小以符合 module_lint 單一函式 100 行上限
7c343be62c SA-413: REQ-309 第二批 hook 事件（SubagentStart、StopFailure、PostToolBatch、PermissionDenied、UserPromptExpansion）

改了哪些檔與原因:
- crates/oh-my-moda-agent/src/loop_.rs：從 run() 獨出 report_stop_failure() 與 run_post_tool_batch_hook()，使單一函式 ≤ 100 行（module_lint 規範）；行為不變。
- crates/oh-my-moda-agent/src/loop_/tool_call.rs：從 process_tool_call() 獨出 check_no_progress()、refuse_hook_denied()、maybe_run_subagent_start()，使單一函式 ≤ 100 行；行為不變。

驗收條件:
- cargo check -p oh-my-moda-hooks -p oh-my-moda-agent：無錯誤。
- cargo test -p oh-my-moda-hooks：293 passed。
- cargo test -p oh-my-moda-agent --test it：297 passed（含 sa413_hooks 5 筆）。
- module_lint.py：OK 1737（重構前 FAIL 2，run 與 process_tool_call 均超 100 行；重構後全綠）。

尚未完成（另派後續單）: PermissionDenied 與 UserPromptExpansion 的代理端觸發點未接線（需新增 denials::Source::Classifier，並在 skill_shell.rs 展開路徑呼叫 run_user_prompt_expansion；詳見交接單 Reply「尚未完成」）。

**暫緩合併：** lead 審查不通過（PermissionDenied、UserPromptExpansion 未接線卻列為支援）；通過後由 lead 移除本行。
