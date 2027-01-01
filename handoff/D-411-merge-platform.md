**Task ID:** D-411
**PR:** #1176 https://github.com/wusung/oh-my-moda/pull/1176
**分支：** D-411-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-411-swe-20262792
**Head：** b06b417b0b7ed7e2dfdada171ca38da2e742c4f2
**標題：** 送出模型請求前一律檢查 deniedModels
**開立：** task_pr.py 2027-01-01 18:30:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-411
**分支:** D-411-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-411-swe-20262792

本次修正：PR #1176 與 main 衝突（退回原因：衝突，見 handoff/D-411-verify-fail.md）。在 worktree 執行 `git merge main`（不 rebase／force），解決衝突：
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：採 main 端 `mod sa384_plugin_mcp;` / `mod sa384_plugin_mcp_policy;`（兩檔已存在於分支），消除與分支端 `// sa384` 註解的衝突。
- docs/notes/swe/D-411.md：補記 2027-01-01 swe-20262916 輪結果、根因、教訓。
以上兩檔已與修正一起 commit：487dccfc35（合併提交，parents 711db31196 + 5853e1f0c7）。

main..HEAD：
487dccfc35 D-411: 解決與 main 的合併衝突（PR #1176）
711db31196 Merge branch 'main' into D-411-swe-20262792
d76d9f9e0a Merge branch 'main' into D-411-swe-20262792
1e9489f343 Merge branch 'TESTLIST-anchors' into D-411-swe-20262792
7fe788aedc Merge branch 'main' into D-411-swe-20262792
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
758f4dc299 D-411: deniedModels 判斷移到取金鑰之前
12c959a385 D-411: moda/ 前綴兩個方向都封鎖
d385f960e7 D-411: 模型用戶端送出前檢查 deniedModels
7ccd61e842 D-411: 送出前把關的重現測試

驗收條件（D-411-merge-platform.md）：
- 三個模型用戶端在送出請求前一律檢查 deniedModels，被封鎖就回錯，不送出，也不改試其他模型。
- 比對用戶端的模型名稱與實際送出的 ID：內建端點的 m1 與 moda/m1 視為同一個模型；自訂供應商的 acme/m1 不受 moda/m1 影響。
- 只檢查封鎖。availableModels 的缺口由 D-415 處理。
- 每個入口的測試都跑兩次，只改封鎖的名稱：封鎖目標時假伺服器收不到該模型，改封鎖別的模型時收得到。

本輪驗證：QUICK PASS oh-my-moda-cli d411_：13 項通過（run 53106204641，https://github.com/wusung/oh-my-moda/actions/runs/53106204641）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
