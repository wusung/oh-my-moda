**Task ID:** D-416
**PR:** #1175 https://github.com/wusung/oh-my-moda/pull/1175
**分支：** D-416-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796
**Head：** fc0e02b1136106b6261619fb90523eb608c1f6a6
**標題：** 停用 hook 的設定也套用到狀態列命令
**開立：** task_pr.py 2027-01-01 15:38:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-416
**分支:** D-416-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796

重推原因：PR #1175 與 main 衝突（GitHub 無法合併），退回原因：衝突（D-416-verify-fail.md）。在 worktree 內 `git merge main` 解衝突，tests/it/main.rs sa384 模組登記衝突採 main 內容（mod sa384_plugin_mcp、mod sa384_plugin_mcp_policy），commit fc0e02b113（與筆記 docs/notes/swe/D-416.md 同一提交），docs/usage.md 自動合併。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796 log --oneline main..HEAD`：
fc0e02b113 D-416: 解決與 main 的合併衝突（tests/it/main.rs sa384 模組登記）
4f711870bb Merge branch 'main' into D-416-swe-20262796
c8176186d7 D-416: 合入 main 並解決測試清單衝突（d416 與 d420 並存），同步 D-416 筆記
dabbe8ac25 Merge branch 'TESTLIST-anchors' into D-416-swe-20262796
d8c23a3605 Merge branch 'main' into D-416-swe-20262796
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
00299743b0 D-416: 狀態列命令受 disableAllHooks 與 allowManagedHooksOnly 限制
96e856d27f D-416: 狀態列命令受 hook 政策限制的測試（修正前失敗）

驗收條件（來自 D-416-merge-platform.md PR 說明）：
- managed 設定 `disableAllHooks: true`：所有狀態列命令都不執行。
- managed 設定 `allowManagedHooksOnly`，或其他設定檔設定 `disableAllHooks`：只執行 managed 的 `statusLine`。managed 沒有設定時，顯示內建狀態列。
- 專案設定的 `disableAllHooks: false` 不能解除使用者的停用。會話中改設定檔，限制仍然有效。
- `--bare` 本身不停用狀態列命令，與 Claude Code 相同。

本次驗證：quick_test.py test oh-my-moda-cli d416_ → QUICK PASS，6 passed / 0 failed（GitHub run 53107747281）。

本輪不合併、不移除 worktree、不直接執行 gh，不 prompt platform；推進器之後會關本 tab。
