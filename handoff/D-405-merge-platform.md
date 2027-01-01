**Task ID:** D-405
**PR:** #1165 https://github.com/wusung/oh-my-moda/pull/1165
**分支：** D-405-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-405-swe-20262796
**Head：** 1f8898729b85685d505a2e1863bd09a127ac249b
**標題：** 帶 if 的 hook 不能核准工具呼叫
**開立：** task_pr.py 2027-01-01 15:58:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-405
**分支:** D-405-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-405-swe-20262796
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-405-swe-20262886.md

本次修正與原因：PR #1165 與 main 衝突（HEAD c5c30e2d49、main 4a9aea7411），退回原因：衝突（D-405-verify-fil.md）。在 worktree 內 `git merge --no-commit main`（不 rebase／force），僅 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 衝突（`// sa384` 佔位 vs main 的兩筆 `mod`），採 main 端兩行並已 commit（1f8898729b），HEAD 與最新 main 同步，無衝突。GitHub quick-test oh-my-moda-cli d405_hook_if：QUICK PASS（10 passed；run https://github.com/wusung/oh-my-moda/actions/runs/53109719527）。補 `docs/notes/swe/D-405.md` `## 2027-01-01 swe-20262923` 節（結果／根因／教訓）。

改了哪些檔與原因：
- docs/notes/swe/D-405.md：加入 2027-01-01 swe-20262923 筆記（結果／根因／教訓）。
- merge main：解決 PR #1165 與 main 的衝突，同步最新 main（tests/it/main.rs 採 main 端兩行 mod sa384）。

git log --oneline main..HEAD：
1f8898729b D-405: 合 main 解 PR #1165 衝突，補 2027-01-01 swe-20262923 筆記
c5c30e2d49 Merge branch 'main' into D-405-swe-20262796
c4e98ea3dc D-405: 合 main 解 PR #1165 衝突，補 2027-01-01 swe-20262886 筆記
ed4bdcbe03 Merge branch 'main' into D-405-swe-20262796
94b9fc861d Merge branch 'main' into D-405-swe-20262796
5fd63c12ea D-405: 合併 main 並解測試清單衝突（保留 d405_hook_if、d420_session_start_long、sa415_param_rules 依字母序）
c70f4c3ddd Merge branch 'main' into D-405-swe-20262796
35d3d494f1 Merge branch 'TESTLIST-anchors' into D-405-swe-20262796
56af3d1f74 Merge branch 'main' into D-405-swe-20262796
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
4233784777 D-405: 帶 if 的 hook 不能核准
ae93bfa384 D-405: 帶 if 的 hook 不能核准的測試（修正前失敗）

驗收條件：
- 帶 `if` 的 hook 不能核准。`PreToolUse` 的 `allow`／`approve` 視為沒有決定，`PermissionRequest` 的核准與其中的改寫不採用。
- `PreToolUse` 的 `updatedInput` 仍會改寫，改寫後的輸入照一般權限流程重新判定。
- 拒絕、詢問、結束碼 2 等照舊生效。
- 設定檔中有帶 `if` 的 hook 時，每個檔案、每個事件警告一次，不含條件與命令內容。
- 適用設定檔、外掛、代理定義與 HTTP hook。

這是行為變更：依賴帶 `if` 的 hook 自動核准的設定，會改為詢問；`-p` 則依權限規則拒絕。
