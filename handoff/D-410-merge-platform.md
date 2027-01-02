**Task ID:** D-410
**PR:** #1226 https://github.com/wusung/oh-my-moda/pull/1226
**分支：** D-410-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-410-swe-20262788
**Head：** b70f2e9bc5cd252676623b816080c04cd5df8ba0
**標題：** 設定檔解析失敗時不再當成空檔覆寫
**開立：** task_pr.py 2027-01-02 04:26:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-410
**分支:** D-410-swe-20262788

設定檔是壞 JSON、讀取失敗或頂層不是物件時，ommd 以前把它當成空物件覆寫，使用者原有的 deny 規則等設定會消失。現在一律回報錯誤、結束碼非零、不寫入。參數錯誤（例：`/output-style nosuch`）的結束碼不變。

Commit `b70f2e9bc`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-config `--lib`：1364 項通過（run 53193170887）
- oh-my-moda-agent `--lib`：1759 項通過（run 53193450064）
- oh-my-moda-cli `--lib`：318 項通過（run 53193799102）
- oh-my-moda-cli `d410_`：7 項通過（run 53194137838）
- oh-my-moda-cli `d375_`：6 項通過（run 53194502428）
