**Task ID:** SA-138
**PR:** #1228 https://github.com/wusung/oh-my-moda/pull/1228
**分支：** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**Head：** 31092036ed3a50fc3546a079f4ed850d0d4244bc
**標題：** SA-138: hook 長時間執行時送 tool_progress 心跳
**開立：** task_pr.py 2027-01-02 06:12:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-138
**分支:** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-138-swe-20263036.md
**git log --oneline main..HEAD:**
31092036ed SA-138: d201 支援事件清單補上 SubagentStart，修正 PR CI 失敗
e932d93614 SA-138: dispatch SubagentStart hook when a subagent starts, so its hook runs
851f3afd42 SA-138: 讓 ommd 觸發 SubagentStart 事件，修正 sa138 期望的 hook 執行
bf9cb3d591 Merge branch 'main' into SA-138-swe-20262788
2778a4d742 SA-138: 刪除舊的逐 hook 計時
427a4156ae SA-138: stream-json 在長時間 hook 期間送 tool_progress 心跳

**改了哪些檔與原因:**
- crates/oh-my-moda-config/src/settings/hook_events.rs：把 SubagentStart 從 UNSUPPORTED 移到 SUPPORTED（SA-138，REQ-129 FR-129-10），僅讓 SubagentStart hook 能被 dispatch，不送進度心跳。
- crates/oh-my-moda-hooks/src/hook.rs：新增 SubagentStartInput 與 Hooks::run_subagent_start，執行全部符合的 SubagentStart hook（command + http），失敗不阻擋子代理啟動；configured() 從 pub(crate) 改為 pub。
- crates/oh-my-moda-hooks/src/lib.rs：匯出 SubagentStartInput。
- crates/oh-my-moda-agent/src/tool/agent.rs：run_subagent 執行前若設定檔有 SubagentStart hook 就執行它；session_id 改為 clone 傳入避免 borrow-after-move。
- crates/oh-my-moda-cli/tests/it/d201_hook_events.rs：`hooks_command_lists_supported_events` 預期清單補上 `SubagentStart`（SA-138 已加入 SUPPORTED，否則 `ommd hooks` 輸出與斷言不符，CI FAIL）。
- docs/notes/swe/SA-138.md：補 2027-01-02 swe-20263036 筆記（結果、根因、教訓）。

**驗收條件:**
- d201_hook_events 9/9 通過（quick_test QUICK PASS，run 53207111204）。
- sa138_hook_heartbeat::sends_only_for_main_conversation_events；slave 小測試 5/5 通過。
- module_lint：MODULE-LINT OK。
- 不合併、不直接執行 gh、不移除 worktree；交由 pr-merge.sh 合併。
