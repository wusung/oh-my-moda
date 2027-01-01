**Task ID:** SA-138
**PR:** #1228 https://github.com/wusung/oh-my-moda/pull/1228
**分支：** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**Head：** e932d93614acef93ba57a3a3400f3ae605b86366
**標題：** SA-138: hook 長時間執行時送 tool_progress 心跳
**開立：** task_pr.py 2027-01-02 05:14:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-138
**分支:** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-138-swe-20263027.md；原單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-138-lead.md
**git log --oneline main..HEAD:**
e932d93614 SA-138: dispatch SubagentStart hook when a subagent starts, so its hook runs
851f3afd42 SA-138: 讓 ommd 觸發 SubagentStart 事件，修正 sa138 期望的 hook 執行
bf9cb3d591 Merge branch 'main' into SA-138-swe-20262788
2778a4d742 SA-138: 刪除舊的逐 hook 計時
427a4156ae SA-138: stream-json 在長時間 hook 期間送 tool_progress 心跳

**改了哪些檔與原因:**
- crates/oh-my-moda-config/src/settings/hook_events.rs：把 SubagentStart 從 UNSUPPORTED 移到 SUPPORTED，使其 hook 不再被視為不支援；SubagentStart 本身不送進度心跳（REQ-129 FR-129-10），僅讓其 hook 能被 dispatch。
- crates/oh-my-moda-hooks/src/hook.rs：新增 SubagentStartInput 與 Hooks::run_subagent_start，執行全部符合的 SubagentStart hook（command + http），失敗不阻擋子代理啟動；把 configured() 從 pub(crate) 改為 pub，供 agent crate 呼叫。
- crates/oh-my-moda-hooks/src/lib.rs：匯出 SubagentStartInput。
- crates/oh-my-moda-agent/src/tool/agent.rs：在 run_subagent 子代理執行前，若設定檔有 SubagentStart hook 就執行它；session_id 改為 clone 傳入避免 borrow-after-move。
- crates/oh-my-moda-cli/tests/it/main.rs：merge main 時被捨棄的 15 個 mod 登記依字母序補回，並保留 SA-138 的 mod sa138_hook_heartbeat，使 module_lint 通過。

**驗收條件:**
- sa138_hook_heartbeat::sends_only_for_main_conversation_events 不再於 line 77 失敗（ran 集合現包含 SubagentStart）；slave 小測試 5/5 通過。
- quick_test: sa138_（5 passed）、oh-my-moda-hooks --lib（249 passed）、oh-my-moda-agent --lib（1760 passed）、oh-my-moda-cli d111_（5 passed）皆 QUICK PASS。
- module_lint：MODULE-LINT OK 1689。
- 不合併、不直接執行 gh、不移除 worktree；交由 pr-merge.sh 合併。
