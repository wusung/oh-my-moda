**Task ID:** D-411
**PR:** #1176 https://github.com/wusung/oh-my-moda/pull/1176
**分支：** D-411-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-411-swe-20262792
**Head：** e1662d48974e59665f65a361590422bb9330e152
**標題：** 送出模型請求前一律檢查 deniedModels
**開立：** task_pr.py 2027-01-01 18:35:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-411
**分支:** D-411-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-411-swe-20262792

本次修正：PR #1176 與 main 衝突（退回原因：衝突，見 handoff/D-411-verify-fail.md）。在 worktree 執行 `git merge main`（不 rebase／force），解決衝突：
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：採 main 端 `mod` 宣告，消除與分支端 `//` 註解的衝突。
- docs/notes/swe/D-411.md：補記 2027-01-01 swe-20262955 輪結果、根因、教訓。

main..HEAD：
e1662d4897 D-411: PR 檢查沒過修正，補記 swe-20262955 筆記
87bb410487 Merge branch 'main' into D-411-swe-20262792
b06b417b0b D-411: 解決與 main 的合併衝突（PR #1176，重推）
487dccfc35 D-411: 解決與 main 的合併衝突（PR #1176）
711db31196 Merge branch 'main' into D-411-swe-20262792
d76d9f9e0a Merge branch 'main' into D-411-swe-20262792
1e9489f343 Merge branch 'TESTLIST-anchors' into D-411-swe-20262792
7fe788aedc Merge branch 'main' into D-411-swe-20262792
758f4dc299 D-411: deniedModels 判斷移到取金鑰之前
12c959a385 D-411: moda/ 前綴兩個方向都封鎖
d385f960e7 D-411: 模型用戶端送出前檢查 deniedModels
7ccd61e842 D-411: 送出前把關的重現測試

驗收條件（D-411-merge-platform.md）：
- 三個模型用戶端在送出請求前一律檢查 deniedModels，被封鎖就回錯，不送出，也不改試其他模型。
- 比對用戶端的模型名稱與實際送出的 ID：內建端點的 m1 與 moda/m1 視為同一個模型；自訂供應商的 acme/m1 不受 moda/m1 影響。
- 只檢查封鎖。availableModels 的缺口由 D-415 處理。
- 每個入口的測試都跑兩次，只改封鎖的名稱：封鎖目標時假伺服器收不到該模型，改封鎖別的模型時收得到。

本輪驗證：QUICK PASS oh-my-moda-cli d411_：13 項通過（run 53126038391）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1176 6898e4ac2f8c4ba63d991740e362f58f32ff7112（pr_merge.py）
