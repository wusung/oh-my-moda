**Task ID:** D-409
**PR:** #1150 https://github.com/wusung/oh-my-moda/pull/1150
**分支：** D-409-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-409-swe-20262792
**Head：** eb91a319bbd10d2eda38843a234ddb24a96ccdfa
**標題：** deniedModels 只寫模型名稱時也封鎖自訂供應商的預設模型
**開立：** task_pr.py 2027-01-01 02:46:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-409
**分支:** D-409-swe-20262792

`deniedModels` 只寫模型名稱（例如 `m1`）時，用 `OMMD_MODEL=acme/m1` 指定自訂供應商的預設模型，可以繞過封鎖。其他選擇模型的入口原本就會比對兩種名稱，只有預設模型這條路徑漏掉。

- 預設模型的封鎖同時比對完整名稱與供應商後的名稱，包含別名展開後的結果。
- 開啟 `enforceAvailableModels` 時，改選的模型也會跳過被封鎖的條目。
- 未開啟 `enforceAvailableModels` 時，預設模型不在 `availableModels` 仍可啟動，維持不變。
- 名稱含 `/` 但不是已設定的自訂供應商，行為不變。

其他會送出被封鎖模型的路徑（`modelOverrides`、auto 模式分類器等）由 D-411 處理。

Commit `eb91a319b`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1330 項通過（run 53014407630）
- oh-my-moda-cli `d409_`：5 項通過（run 53016066236）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
