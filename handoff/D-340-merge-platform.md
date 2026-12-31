**Task ID:** D-340
**PR:** #1145 https://github.com/wusung/oh-my-moda/pull/1145
**分支：** D-340-swe-20262794
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-340-swe-20262794
**Head：** 21d8f41a3bc1c2e92526eb6288d5d595c4e2c311
**標題：** 修正七個不穩定的測試
**開立：** task_pr.py 2027-01-01 02:10:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-340
**分支:** D-340-swe-20262794

修正七個在 CI 上偶發失敗的測試，只改測試，不改產品程式。

- 時間戳跨秒、讀取剛啟動的子行程參數、檔案鎖尚未釋放：改為比較前後時間或輪詢到條件成立（有上限，逾時失敗）。
- 心跳測試：由固定睡眠改為看到第 2 則心跳才讓工具結束。
- MCP 設定測試：以實際送出的請求數與工具清單判斷，不再依賴累積畫面上的提示字元。
- 會改 `HOME` 的單元測試共用同一把鎖，並持有到測試結束。
- `d196_support` 失敗時多印請求與子行程輸出，斷言不變。

## 測試

Commit `21d8f41a3`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1329 項通過（run 53010807521）
- oh-my-moda-agent `--lib`：1724 項通過（run 53011226204）
- oh-my-moda-cli `--lib`：318 項通過（run 53011610686）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1145 9b75072e8ce13ae6ea6149d1c4a2322f0c9c68c1（pr_merge.py）
