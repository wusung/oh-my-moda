**Task ID:** SA-138
**PR:** #1228 https://github.com/wusung/oh-my-moda/pull/1228
**分支：** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**Head：** 6669bd77f7267d9026ac6a459001d937cce8b9df
**標題：** hook 長時間執行時送 tool_progress 心跳
**開立：** task_pr.py 2027-01-02 12:52:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-138
**分支:** SA-138-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-138-swe-20262788
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-138-swe-20263076.md

**git log --oneline main..HEAD:**

6669bd77f7 SA-138: merge main 同步基準，觸發 d135 CI 重推；補 2027-01-02 swe-20263076 筆記

**本次修正與原因:**

- PR #1228 CI 仍於 `d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack` 失敗（run 53242530533，head d663dfb5b7）。d135 在 `--print` 一般模式，不碰 SA-138 的 stream-json 心跳與 SubagentStart 路徑，判定為 main 基準問題，**不實作修正**（見 handoff/SA-138-verify-fail.md 與 docs/notes/swe/SA-138.md 第 2027-01-02 swe-20263076 節）。
- `d201_hook_events::hooks_command_lists_supported_events` 已在 31092036ed 修正（SubagentStart 列入支援事件清單），預期 9/9 通過。
- 本輪：`git merge main`（不 rebase）同步已修好的 main 基準，觸發 d135 CI 重推；新 head 6669bd77f7；未改 crate 原始碼，僅同步基準與補筆記。

**改了哪些檔與原因:**

- docs/notes/swe/SA-138.md：補 2027-01-02 swe-20263076 筆記（結果、根因、教訓）。
- merge main 帶入 main 上的 handoff/ 與 docs/ 同步（僅同步基準，不屬 SA-138 行為改動）。

**驗收條件:**

- d201_hook_events 9/9 通過（GitHub quick_test；本輪須 QUICK PASS）。
- sa138_hook_heartbeat 5/5 通過（已驗）。
- module_lint：MODULE-LINT OK（未改 crate 檔，無新增違規）。
- 本機 cargo check oh-my-moda-cli：QUICK PASS local 6669bd77f。
- 不合併、不直接執行 gh、不移除 worktree；交由 pr-merge.sh 合併。
