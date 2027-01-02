**Task ID:** D-416
**PR:** #1175 https://github.com/wusung/oh-my-moda/pull/1175
**分支：** D-416-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796
**Head：** be452d3677fa5df3ac058bc2304c8d159ddbad05
**標題：** 停用 hook 的設定也套用到狀態列命令
**開立：** task_pr.py 2027-01-01 18:53:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-416
**分支:** D-416-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-416-verify-fail.md、/home/ubuntu/Workspace/oh-my-moda/handoff/D-416-merge-platform.md

重推原因：PR #1175 與 main 衝突（GitHub 無法合併），退回原因：衝突（D-416-verify-fail.md）。在 worktree 內 `git merge main` 解衝突，tests/it/main.rs sa415 模組登記衝突採 main 內容（mod sa415_param_rules；測試檔 sa415_param_rules.rs 已隨合併進入），commit be452d3677；之前的 sa384 衝突在 fc0e02b113 已解決。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-416-swe-20262796 log --oneline main..HEAD`：
be452d3677 D-416: 合併 main，解決 tests/it/main.rs sa415 模組登記衝突
fc0e02b113 D-416: 解決與 main 的合併衝突（tests/it/main.rs sa384 模組登記）
4f711870bb Merge branch 'main' into D-416-swe-20262796
c8176186d7 D-416: 合入 main 並解決測試清單衝突（d416 與 d420 並存），同步 D-416 筆記
dabbe8ac25 Merge branch 'TESTLIST-anchors' into D-416-swe-20262796
d8c23a3605 Merge branch 'main' into D-416-swe-20262796
00299743b0 D-416: 狀態列命令受 disableAllHooks 與 allowManagedHooksOnly 限制
96e856d27f D-416: 狀態列命令受 hook 政策限制的測試（修正前失敗）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-config/src/settings/hook_policy.rs：apply 另以 evaluate(&switches, &others, false) 求狀態列範圍，清掉不在範圍內那一層的 statusline；--bare 不受影響。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d416_status_line_policy.rs：新增 6 項狀態列 hook 政策整合測試（managed disableAllHooks / allowManagedHooksOnly / 使用者 local / --settings disableAllHooks / 專案 false 不解除 / 會話中改命令 / --bare）。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：加入 mod d416_status_line_policy；合併 main 時加入 mod sa415_param_rules。
- docs/usage.md：補狀態列章節（v0.12.0 起，尚未出版）。
- docs/notes/swe/D-416.md：加 2027-01-01 swe-20262919 與本輪筆記。

驗收條件（來自 D-416-merge-platform.md PR 說明）：
- managed 設定 `disableAllHooks: true`：所有狀態列命令都不執行。
- managed 設定 `allowManagedHooksOnly`，或其他設定檔設定 `disableAllHooks`：只執行 managed 的 `statusLine`。managed 沒有設定時，顯示內建狀態列。
- 專案設定的 `disableAllHooks: false` 不能解除使用者的停用。會話中改設定檔，限制仍然有效。
- `--bare` 本身不停用狀態列命令，與 Claude Code 相同。

本次驗證（GitHub quick_test）：
- oh-my-moda-cli d416_：QUICK PASS，6 passed / 0 failed（run 53127170703）
- oh-my-moda-cli d174_：QUICK PASS，24 passed / 0 failed（run 53127568994）
- oh-my-moda-cli sa096_：QUICK PASS，5 passed / 0 failed（run 53127867962）

本輪不合併、不移除 worktree、不直接執行 gh，不 prompt platform；推進器之後會關本 tab。
