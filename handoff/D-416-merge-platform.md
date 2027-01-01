**Task ID:** D-416
**PR:** #1175 https://github.com/wusung/oh-my-moda/pull/1175
**分支：** D-416-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796
**Head：** c8176186d7825e604ebd0c19ff8ae670a4be74a6
**標題：** 停用 hook 的設定也套用到狀態列命令
**開立：** task_pr.py 2027-01-01 10:28:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-416
**分支:** D-416-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796
**交接單:** handoff/D-416-swe-20262860.md

本次修正：解決 PR #1175 與 main 的合併衝突（退回原因：衝突，見 handoff/D-416-verify-fail.md）。在 worktree 內 `git merge main`（不 rebase／force），解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 兩處衝突，使本任務的 `d416_status_line_policy` 與 main 的 `d420_session_start_long` 並存；`sa415_param_rules` 與 sa 註釋位並存。D-416 本身的程式碼修正（`settings/hook_policy.rs` 將 `statusline` 納入 `apply` 的範圍評估）與測試維持不變，不擴大範圍。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796 log --oneline main..HEAD`：
c8176186d7 D-416: 合入 main 並解決測試清單衝突（d416 與 d420 並存），同步 D-416 筆記
dabbe8ac25 Merge branch 'TESTLIST-anchors' into D-416-swe-20262796
d8c23a3605 Merge branch 'main' into D-416-swe-20262796
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
00299743b0 D-416: 狀態列命令受 disableAllHooks 與 allowManagedHooksOnly 限制
96e856d27f D-416: 狀態列命令受 hook 政策限制的測試（修正前失敗）

驗收條件（D-416-merge-platform.md）：
- managed 設定 `disableAllHooks: true`：所有狀態列命令都不執行。
- managed 設定 `allowManagedHooksOnly`，或其他設定檔設定 `disableAllHooks`：只執行 managed 的 `statusLine`。managed 沒有設定時，顯示內建狀態列。
- 專案設定的 `disableAllHooks: false` 不能解除使用者的停用。會話中改設定檔，限制仍然有效。
- `--bare` 本身不停用狀態列命令，與 Claude Code 相同。

驗證：quick_test check oh-my-moda-cli → QUICK PASS local c8176186d；quick_test test oh-my-moda-cli d416_ → 6 項通過（run 53075612505）。
