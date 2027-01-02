**Task ID:** SA-138
**PR:** #1228 https://github.com/wusung/oh-my-moda/pull/1228
**分支：** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**Head：** 65dae4f8067d13049372b49fb6f8140451a98ce1
**標題：** SA-138: hook 長時間執行時送 tool_progress 心跳
**開立：** task_pr.py 2027-01-02 08:48:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-138
**分支:** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-138-swe-20263050.md
**git log --oneline main..HEAD:**
65dae4f806 SA-138: merge main 同步基準，觸發 d135 CI 重推；補 2027-01-02 swe-20263050 筆記
dbae9729ff Merge branch 'main' into SA-138-swe-20262788
31092036ed SA-138: d201 支援事件清單補上 SubagentStart，修正 PR CI 失敗
e932d93614 SA-138: dispatch SubagentStart hook when a subagent starts, so its hook runs
851f3afd42 SA-138: 讓 ommd 觸發 SubagentStart 事件，修正 sa138 期望的 hook 執行
bf9cb3d591 Merge branch 'main' into SA-138-swe-20262788
2778a4d742 SA-138: 刪除舊的逐 hook 計時
427a4156ae SA-138: stream-json 在長時間 hook 期間送 tool_progress 心跳

**本次修正與原因:**
- PR #1228 CI FAIL：`d201_hook_events::hooks_command_lists_supported_events`（`SubagentStart` 已移入 `SUPPORTED`，測試預期清單未同步，已在 31092036ed 補上）；`d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack` 與 SA-138 代碼路徑無關（`--print` 一般模式，不碰 stream-json heartbeat 與 SubagentStart hook），係 main 基準壞了導致，不實作修改。
- 本輪：`git merge main`（不 rebase）同步已修好的 main 基準，觸發 d135 CI 重推；僅本任務相關的 d201 測試斷言已修正。
- 補 2027-01-02 swe-20263050 筆記（結果、根因、教訓）。

**改了哪些檔與原因:**
- docs/notes/swe/SA-138.md：補 2027-01-02 swe-20263050 筆記。
- merge main 帶入 main 上的 handoff/ 與其他檔同步（僅同步基準，不屬 SA-138 行為改動）。

**驗收條件:**
- d201_hook_events 9/9 通過（quick_test QUICK PASS，run 53224959519）。
- sa138_hook_heartbeat::sends_only_for_main_conversation_events；slave 小測試 5/5 通過。
- module_lint：MODULE-LINT OK。
- 不合併、不直接執行 gh、不移除 worktree；交由 pr-merge.sh 合併。
