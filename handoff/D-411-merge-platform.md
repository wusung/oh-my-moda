**Task ID:** D-411
**PR:** #1176 https://github.com/wusung/oh-my-moda/pull/1176
**分支：** D-411-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-411-swe-20262792
**Head：** 1e9489f343e44ea13d764b4e5efc8f69c465fd00
**標題：** 送出模型請求前一律檢查 deniedModels
**開立：** task_pr.py 2027-01-01 06:52:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-411
**分支:** D-411-swe-20262792

`deniedModels` 只在選擇模型時檢查，所以有多條路徑可以繞過：`modelOverrides` 指到被封鎖的模型、auto 模式分類器、安全拒絕後的替代模型、`--continue`、備援模型、Agent 工具的別名等。

- 三個模型用戶端在送出請求前一律檢查，被封鎖就回錯，不送出，也不改試其他模型。
- 比對用戶端的模型名稱與實際送出的 ID。內建端點的 `m1` 與 `moda/m1` 視為同一個模型；自訂供應商的 `acme/m1` 不受 `moda/m1` 影響。
- 只檢查封鎖。`availableModels` 的缺口由 D-415 處理。

每個入口的測試都跑兩次，只改封鎖的名稱：封鎖目標時假伺服器收不到該模型，改封鎖別的模型時收得到。

Commit `1e9489f34`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-model `--lib`：214 項通過（run 53050393988）
- oh-my-moda-agent `--lib`：1736 項通過（run 53050656234）
- oh-my-moda-cli `d411_`：13 項通過（run 53051031159）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
