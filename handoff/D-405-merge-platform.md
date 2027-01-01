**Task ID:** D-405
**PR:** #1165 https://github.com/wusung/oh-my-moda/pull/1165
**分支：** D-405-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-405-swe-20262796
**Head：** 54f1ad87c143658729ad1de7f7a6bcf6cb300c9f
**標題：** 帶 if 的 hook 不能核准工具呼叫
**開立：** task_pr.py 2027-01-01 19:08:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-405
**分支:** D-405-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-405-swe-20262796
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-405-swe-20262886.md

本次修正與原因：PR #1165 與 main 衝突（HEAD 1f8898729b、main f21a3af368 後續推進至最新），退回原因：衝突（D-405-verify-fail.md："PR #1165 與 main 衝突…GitHub 無法合併；退回原因：衝突"）。在 worktree 內 `git merge main`（不 rebase／force），`oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 衝突：HEAD 端的重複 `mod d420_session_start_long;`、`mod sa415_param_rules;` 移除，保留字母序正確的單一宣告；`sa415_param_rules` 採 main 端 `mod sa415_param_rules;`；保留本分支的 `d405_hook_if` 與 main 端的 `d428_forged_gitfile`；`docs/usage.md` 自動合併。HEAD 與最新 main 同步，無衝突。GitHub quick-test oh-my-moda-cli d405_hook_if：QUICK PASS（10 passed；run https://github.com/wusung/oh-my-moda/actions/runs/53129571857）。補 `docs/notes/swe/D-405.md` `## 2027-01-01 swe-20262962` 節（結果／根因／教訓）。

改了哪些檔與原因：
- docs/notes/swe/D-405.md：加入 2027-01-01 swe-20262962 筆記（結果／根因／教訓）。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：解合併衝突，測試 mod 宣告各保留一筆、依字母序。
- docs/usage.md：merge main 自動合併。
- 合 main 至分支：同步最新 main。

git log --oneline main..HEAD：
54f1ad87c1 Merge branch 'main' into D-405-swe-20262796
1a52dfee20 D-405: 合最新 main 解 PR #1165 衝突，補 2027-01-01 swe-20262962 筆記
1f8898729b D-405: 合 main 解 PR #1165 衝突，補 2027-01-01 swe-20262923 筆記
c5c30e2d49 Merge branch 'main' into D-405-swe-20262796
c4e98ea3dc D-405: 合 main 解 PR #1165 衝突，補 2027-01-01 swe-20262886 筆記
ed4bdcbe03 Merge branch 'main' into D-405-swe-20262796
94b9fc861d Merge branch 'main' into D-405-swe-20262796
5fd63c12ea D-405: 合併 main 並解測試清單衝突（保留 d405_hook_if、d420_session_start_long、sa415_param_rules 依字母序）
c70f4c3ddd Merge branch 'main' into D-405-swe-20262796
35d3d494f1 Merge branch 'TESTLIST-anchors' into D-405-swe-20262796
56af3d1f74 Merge branch 'main' into D-405-swe-20262796
4233784777 D-405: 帶 if 的 hook 不能核准
ae93bfa384 D-405: 帶 if 的 hook 不能核准的測試（修正前失敗）

驗收條件：
- 帶 `if` 的 hook 不能核准。`PreToolUse` 的 `allow`／`approve` 視為沒有決定，`PermissionRequest` 的核准與其中的改寫不採用。
- `PreToolUse` 的 `updatedInput` 仍會改寫，改寫後的輸入照一般權限流程重新判定。
- 拒絕、詢問、結束碼 2 等照舊生效。
- 設定檔中有帶 `if` 的 hook 時，每個檔案、每個事件警告一次，不含條件與命令內容。
- 適用設定檔、外掛、代理定義與 HTTP hook。

這是行為變更：依賴帶 `if` 的 hook 自動核准的設定，會改為詢問；`-p` 則依權限規則拒絕。

**已合入：** PR #1165 cd4321d748f4d81a4adf19fafb17dbdf2bed1922（pr_merge.py）
