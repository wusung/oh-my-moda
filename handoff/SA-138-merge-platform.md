**Task ID:** SA-138
**PR:** #1228 https://github.com/wusung/oh-my-moda/pull/1228
**分支：** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**Head：** 6ec839cfb0eaad2e817bebcae27573b773d74c8b
**標題：** SA-138: hook 長時間執行時送 tool_progress 心跳
**開立：** task_pr.py 2027-01-02 10:16:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-138
**分支:** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-138-swe-20263056.md
**git log --oneline main..HEAD:**

6ec839cfb0 SA-138: 重同步 main 基準，補 2027-01-02 swe-20263056 筆記；d135 為 main 基準問題（--print 一般模式，不碰 SA-138 路徑），不實作修正
8638389e62 Merge branch 'main' into SA-138-swe-20262788（同步基準，觸發 d135 CI 重推）
65dae4f806 SA-138: merge main 同步基準，觸發 d135 CI 重推；補 2027-01-02 swe-20263050 筆記
dbae9729ff Merge branch 'main' into SA-138-swe-20262788
31092036ed SA-138: d201 支援事件清單補上 SubagentStart，修正 PR CI 失敗
e932d93614 SA-138: dispatch SubagentStart hook when a subagent starts, so its hook runs
851f3afd42 SA-138: 讓 ommd 觸發 SubagentStart 事件，修正 sa138 期望的 hook 執行
bf9cb3d591 Merge branch 'main' into SA-138-swe-20262788
2778a4d742 SA-138: 刪除舊的逐 hook 計時
427a4156ae SA-138: stream-json 在長時間 hook 期間送 tool_progress 心跳

**本次修正與原因:**

- PR #1228 CI FAIL（run 53225263697，head 65dae4f806）：僅剩 `d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack` 失敗；`d201_hook_events::hooks_command_lists_supported_events` 已在 31092036ed 修正（SubagentStart 加入支援事件清單）。d135 在 `--print` 一般模式，不碰 SA-138 的 stream-json heartbeat 與 SubagentStart 路徑，已判定為 main 基準問題，**不實作修正**（接 handoff/SA-138-verify-fail.md 與本分支 docs/notes/swe/SA-138.md 第 2027-01-02 swe-20263056 節）。
- 本輪：`git merge main`（不 rebase）同步已修好的 main 基準，觸發 d135 CI 重推；新 head 6ec839cfb0；未改 crate 原始碼，僅同步基準與補筆記。

**改了哪些檔與原因:**

- docs/notes/swe/SA-138.md：補 2027-01-02 swe-20263056 筆記（結果、根因、教訓）。
- merge main 帶入 main 上的 handoff/ 與 docs/ 同步（僅同步基準，不屬 SA-138 行為改動）。

**驗收條件:**

- d201_hook_events 9/9 通過（GitHub quick_test；本輪須 QUICK PASS）。
- sa138_hook_heartbeat 5/5 通過（已驗）。
- module_lint：MODULE-LINT OK（未改 crate 檔，無新增違規）。
- 不合併、不直接執行 gh、不移除 worktree；交由 pr-merge.sh 合併。
